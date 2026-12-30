//! The game in a web page. The page starts the program (`web/launcher.js`) and brings the
//! pack of the chapters while the title stands (`web/downloads.js`); until it is there the
//! files of the pack are asked for but not fetched.

use bevy::asset::io::{AssetReader, AssetReaderError, PathStream, Reader};
use std::future::poll_fn;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

/// How the paths of the files begin that the title needs; the page has them before the
/// game starts. `tools/generate_web_manifest.py` draws the same line.
const TITLE: [&str; 5] = [
    "fonts/",
    "images/ui/",
    "shaders/",
    "audio/ui_",
    "audio/music_menu_",
];

fn of_title(path: &Path) -> bool {
    let path = path.to_string_lossy();
    TITLE.iter().any(|start| path.starts_with(start))
}

/// Holds readers up until it is opened.
#[derive(Default)]
struct Gate {
    open: AtomicBool,
    waiting: Mutex<Vec<Waker>>,
}

impl Gate {
    async fn pass(&self) {
        poll_fn(|context| {
            let mut waiting = self.waiting.lock().unwrap();
            if self.open.load(Ordering::Acquire) {
                return Poll::Ready(());
            }
            if !waiting.iter().any(|one| one.will_wake(context.waker())) {
                waiting.push(context.waker().clone());
            }
            Poll::Pending
        })
        .await;
    }

    fn open(&self) {
        let mut waiting = self.waiting.lock().unwrap();
        self.open.store(true, Ordering::Release);
        waiting.drain(..).for_each(Waker::wake);
    }
}

/// Reads the title's files at once and the others behind the gate.
struct Gated<R> {
    inner: R,
    gate: Arc<Gate>,
}

impl<R: AssetReader> AssetReader for Gated<R> {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        if !of_title(path) {
            self.gate.pass().await;
        }
        self.inner.read(path).await
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        self.inner.read_meta(path).await
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        self.inner.read_directory(path).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.inner.is_directory(path).await
    }
}

#[cfg(target_arch = "wasm32")]
pub use page::{WebPlugin, has_touch, serve_assets};

#[cfg(target_arch = "wasm32")]
mod page {
    use super::*;
    use crate::GameState;
    use crate::chapter::ActiveChapter;
    use crate::door::{Arrived, Bound, Curtain, open_chapter};
    use crate::lang::Lang;
    use crate::settings::Settings;
    use bevy::asset::io::{AssetSourceBuilder, AssetSourceId, wasm::HttpWasmAssetReader};
    use bevy::prelude::*;
    use js_sys::wasm_bindgen::{JsCast, JsValue};
    use js_sys::{Function, Reflect};

    #[derive(Resource)]
    struct Pack(Arc<Gate>);

    /// Before the engine's own plugins: they open the source of the files.
    pub fn serve_assets(app: &mut App) {
        let gate = Arc::new(Gate::default());
        let theirs = gate.clone();
        app.insert_resource(Pack(gate)).register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || {
                Box::new(Gated {
                    inner: HttpWasmAssetReader::new("assets"),
                    gate: theirs.clone(),
                })
            }),
        );
    }

    pub struct WebPlugin;

    impl Plugin for WebPlugin {
        fn build(&self, app: &mut App) {
            app.add_systems(Startup, take_language)
                .add_systems(PreUpdate, fit_canvas)
                .add_systems(
                    OnEnter(GameState::Loading),
                    ask_for_pack.after(open_chapter),
                )
                .add_systems(OnEnter(GameState::Menu), || call("arpgReleaseChapter", &[]))
                .add_systems(
                    Update,
                    (
                        open_pack,
                        turn_back.run_if(in_state(GameState::Loading)),
                        give_language.run_if(resource_changed::<Settings>),
                        report,
                    ),
                );
        }
    }

    fn value(name: &str) -> JsValue {
        web_sys::window()
            .and_then(|window| Reflect::get(window.as_ref(), &name.into()).ok())
            .unwrap_or_default()
    }

    /// A phone, a tablet, or a small computer with a touch screen.
    pub fn has_touch() -> bool {
        let points = Reflect::get(&value("navigator"), &"maxTouchPoints".into());
        points.ok().and_then(|points| points.as_f64()) > Some(0.0)
    }

    /// Calls a function of the page; pages without it need not know.
    fn call(name: &str, with: &[JsValue]) {
        if let Some(function) = value(name).dyn_ref::<Function>() {
            let done = function.apply(&JsValue::NULL, &with.iter().collect());
            if let Err(error) = done {
                error!("{name} failed: {error:?}");
            }
        }
    }

    fn ask_for_pack(bound: Res<Bound>, chapter: Res<ActiveChapter>) {
        if *bound == Bound::Chapter {
            call("arpgPrepareChapter", &[(chapter.0 as u32).into()]);
        }
    }

    /// Its files are read as soon as the page has brought it and the title stands, so that
    /// nothing keeps the title waiting and most is done when somebody sets out.
    fn open_pack(
        pack: Res<Pack>,
        bound: Res<Bound>,
        state: Res<State<GameState>>,
        curtain: Option<Res<Curtain>>,
        mut opened: Local<bool>,
    ) {
        let hidden = *state.get() == GameState::Loading || curtain.is_some();
        let title_comes = hidden && *bound == Bound::Title;
        if !*opened && !title_comes && value("arpgPackReady").is_truthy() {
            *opened = true;
            pack.0.open();
        }
    }

    /// Who sets out before it is there can think better of it.
    fn turn_back(mut bound: ResMut<Bound>, mut state: ResMut<NextState<GameState>>) {
        let status = Reflect::get(&value("arpgChapterDownload"), &"status".into());
        let status = status.ok().and_then(|status| status.as_string());
        if *bound == Bound::Chapter && status.as_deref() == Some("cancelled") {
            *bound = Bound::Title;
            state.set(GameState::Menu);
        }
    }

    /// Lets the page know what can be seen, and that something is missing.
    fn report(
        state: Res<State<GameState>>,
        curtain: Option<Res<Curtain>>,
        arrived: Res<Arrived>,
        mut told: Local<bool>,
    ) {
        let shown = match state.get() {
            _ if curtain.is_some() => "loading",
            GameState::Loading => "loading",
            GameState::Menu => "menu",
            GameState::Playing => "game",
        };
        if let Some(window) = web_sys::window() {
            let _ = Reflect::set(window.as_ref(), &"arpgViewState".into(), &shown.into());
        }
        if arrived.failed && !*told {
            *told = true;
            call("arpgAssetFailure", &[]);
        }
    }

    const LANGUAGE: &str = "open-arpg-language";

    /// The language is chosen on the page first.
    fn take_language(mut settings: ResMut<Settings>) {
        let shelf = web_sys::window().and_then(|window| window.local_storage().ok()?);
        let Some(chosen) = shelf.and_then(|shelf| shelf.get_item(LANGUAGE).ok()?) else {
            return;
        };
        settings.lang = if chosen == "zh-CN" {
            Lang::Chinese
        } else {
            Lang::English
        };
    }

    fn give_language(settings: Res<Settings>, mut known: Local<Option<Lang>>) {
        if known.replace(settings.lang) != Some(settings.lang) {
            let name = match settings.lang {
                Lang::Chinese => "zh-CN",
                Lang::English => "en",
            };
            call("arpgSetLanguage", &[name.into()]);
        }
    }

    /// Zoomed pages and phones report sizes that do not fit where one clicks: what counts
    /// is the canvas as it is seen.
    fn fit_canvas(mut windows: Query<&mut Window>) {
        let Some(browser) = web_sys::window() else {
            return;
        };
        let canvas = browser
            .document()
            .and_then(|page| page.query_selector("canvas").ok().flatten());
        let (Some(canvas), Ok(mut window)) = (canvas, windows.single_mut()) else {
            return;
        };
        let seen = canvas.get_bounding_client_rect();
        let scale = ((browser.device_pixel_ratio() * 1000.0).round() / 1000.0) as f32;
        if seen.width() <= 0.0 || seen.height() <= 0.0 || !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let [width, height] =
            [seen.width(), seen.height()].map(|side| (side * f64::from(scale)).round() as u32);
        if window.resolution.scale_factor_override() != Some(scale) {
            window.resolution.set_scale_factor_override(Some(scale));
        }
        if window.physical_width() != width || window.physical_height() != height {
            window.resolution.set_physical_resolution(width, height);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::ClassId;
    use crate::lang::Both;
    use crate::record::Record;
    use bevy::asset::io::VecReader;
    use bevy::tasks::{block_on, poll_once};

    struct Empty;

    impl AssetReader for Empty {
        async fn read<'a>(&'a self, _: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
            Ok(VecReader::new(Vec::new()))
        }

        async fn read_meta<'a>(
            &'a self,
            _: &'a Path,
        ) -> Result<impl Reader + 'a, AssetReaderError> {
            Ok(VecReader::new(Vec::new()))
        }

        async fn read_directory<'a>(
            &'a self,
            path: &'a Path,
        ) -> Result<Box<PathStream>, AssetReaderError> {
            Err(AssetReaderError::NotFound(path.to_owned()))
        }

        async fn is_directory<'a>(&'a self, _: &'a Path) -> Result<bool, AssetReaderError> {
            Ok(false)
        }
    }

    #[test]
    fn the_pack_waits_for_the_page_and_the_title_does_not() {
        let gate = Arc::new(Gate::default());
        let files = Gated {
            inner: Empty,
            gate: gate.clone(),
        };
        let title = files.read(Path::new("images/ui/title.webp"));
        assert!(block_on(poll_once(title)).is_some_and(|read| read.is_ok()));
        let mut kit = Box::pin(files.read(Path::new("models/kit.forms")));
        assert!(block_on(poll_once(&mut kit)).is_none());
        gate.open();
        assert!(block_on(poll_once(&mut kit)).is_some_and(|read| read.is_ok()));
    }

    /// The page names the hero who goes on before the game has started: it reads their book.
    #[test]
    fn the_page_reads_names_and_levels_as_they_are_written_down() {
        let script = include_str!("../web/launcher.js");
        let heroes = script.split_once("const heroes={").expect("the heroes").1;
        let heroes = heroes.split_once("};").expect("their end").0;
        for id in ClassId::ALL {
            let Both(chinese, english) = &id.class().name;
            let line = format!("{id:?}:{{en:'{english}','zh-CN':'{chinese}'}},");
            assert!(heroes.contains(&line), "{line} is not in web/launcher.js");
            let mut record = Record::new(id, 23);
            record.order = 41;
            let book = ron::to_string(&record).expect("a book");
            // `/growth:\(level:(\d+)/` and `/,order:(\d+)\)$/` of the script.
            assert!(book.contains(",growth:(level:23,"), "{book}");
            assert!(book.ends_with(",order:41)"), "{book}");
        }
    }

    #[test]
    fn the_page_packs_what_the_game_expects() {
        let script = include_str!("../tools/generate_web_manifest.py");
        let line = script.lines().find(|line| line.starts_with("TITLE = "));
        let theirs: Vec<&str> = line
            .expect("the list")
            .split('\'')
            .skip(1)
            .step_by(2)
            .collect();
        assert_eq!(theirs, TITLE);
    }
}
