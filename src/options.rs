//! How the program starts: command line first, then `BEVY_OPEN_ARPG_*`, then defaults.

use crate::chapter::ChapterId;

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub audio: bool,
    /// Played with fingers from the start; else the first touch decides.
    pub touch: bool,
    /// Runs the rules for a number of frames without graphics and ends.
    pub smoke: Option<Smoke>,
    /// Draws into an image under a script instead of opening a window.
    #[cfg(feature = "harness")]
    pub offscreen: bool,
    pub remote: bool,
    pub diagnostics: bool,
    pub processed_assets: bool,
    pub render_profile: Option<RenderProfile>,
    pub window_backend: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Smoke {
    pub frames: u32,
    pub chapter: Option<ChapterId>,
}

/// Which graphics interface to ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderProfile {
    Compatibility,
    Functionality,
    WebGl2,
    Gl,
}

impl Options {
    pub fn from_env_and_args<S: AsRef<str>>(args: impl IntoIterator<Item = S>) -> Self {
        Self::read(args, |name| {
            std::env::var(format!("BEVY_OPEN_ARPG_{name}")).ok()
        })
    }

    fn read<S: AsRef<str>>(
        args: impl IntoIterator<Item = S>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let on = |name: &str| env(name).map(|value| switch(&value));
        let mut smoke = on("HEADLESS_SMOKE").unwrap_or(false);
        let mut frames = env("SMOKE_FRAMES").and_then(|value| value.trim().parse().ok());
        let mut chapter = None;
        let mut options = Self {
            audio: on("AUDIO").unwrap_or(true),
            touch: on("TOUCH").unwrap_or(false),
            smoke: None,
            #[cfg(feature = "harness")]
            offscreen: false,
            remote: on("REMOTE").unwrap_or(false),
            diagnostics: on("DIAGNOSTICS").unwrap_or(false),
            processed_assets: env("ASSET_MODE").as_deref() == Some("processed"),
            render_profile: env("RENDER_PROFILE").and_then(|value| profile(&value)),
            window_backend: None,
        };
        for arg in args {
            let arg = arg.as_ref().trim();
            let (name, value) = arg.split_once('=').unwrap_or((arg, ""));
            match name {
                "--audio" => options.audio = true,
                "--no-audio" | "--mute" => options.audio = false,
                "--touch" => options.touch = true,
                "--headless-smoke" => smoke = true,
                "--windowed" => smoke = false,
                "--smoke-frames" => frames = value.parse().ok(),
                "--smoke-chapter" => {
                    chapter = ChapterId::parse(value);
                    smoke = true;
                }
                "--remote" => options.remote = true,
                "--no-remote" => options.remote = false,
                "--diagnostics" => options.diagnostics = true,
                "--asset-mode" => options.processed_assets = value == "processed",
                "--render-profile" => options.render_profile = profile(value),
                "--x11" => options.window_backend = Some("x11"),
                "--wayland" => options.window_backend = Some("wayland"),
                _ => {}
            }
        }
        options.smoke = smoke.then(|| Smoke {
            frames: frames.unwrap_or(12).clamp(1, 36_000),
            chapter,
        });
        options
    }

    pub fn opens_window(&self) -> bool {
        #[cfg(feature = "harness")]
        if self.offscreen {
            return false;
        }
        self.smoke.is_none()
    }
}

fn switch(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "on" | "yes"
    )
}

fn profile(value: &str) -> Option<RenderProfile> {
    match value.trim().to_ascii_lowercase().as_str() {
        "compat" | "compatibility" => Some(RenderProfile::Compatibility),
        "functionality" | "full" => Some(RenderProfile::Functionality),
        "webgl2" | "webgl" => Some(RenderProfile::WebGl2),
        "gl" | "gles" | "opengl" => Some(RenderProfile::Gl),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(args: &[&str], env: &[(&str, &str)]) -> Options {
        Options::read(args, |name| {
            env.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn a_plain_start_opens_a_window_with_sound() {
        let options = read(&[], &[]);
        assert!(options.opens_window() && options.audio);
    }

    #[test]
    fn the_command_line_wins_over_the_environment() {
        let options = read(
            &["--windowed", "--audio"],
            &[("HEADLESS_SMOKE", "1"), ("AUDIO", "0")],
        );
        assert!(options.smoke.is_none() && options.audio);
    }

    #[test]
    fn a_smoke_run_names_chapter_and_length() {
        let options = read(
            &[
                "--headless-smoke",
                "--smoke-chapter=2",
                "--smoke-frames=120",
            ],
            &[],
        );
        assert_eq!(
            options.smoke,
            Some(Smoke {
                frames: 120,
                chapter: Some(ChapterId::HollowBastion)
            })
        );
        assert!(!options.opens_window());
    }

    #[test]
    fn render_profiles_have_short_names() {
        assert_eq!(
            read(&["--render-profile=compat"], &[]).render_profile,
            Some(RenderProfile::Compatibility)
        );
    }
}
