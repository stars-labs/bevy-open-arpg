//! What everything looks like: colours, letters, bronze, signs, and how large it is drawn.
//! All lengths in the interface are pixels of a picture 1080 high (of a phone 390 across);
//! `Form` says how many real ones that makes.

use super::paint::{
    Chart, Feed, FrameTable, Frames, Gauge, Halo, Humour, Icons, Orb, PIECES, Veil,
};
use crate::data::load_ron;
use crate::hero::ClassId;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::TextureUsages;
use bevy::text::{FontSize, FontSource, LineHeight};
use serde::Deserialize;
use std::collections::HashMap;

pub const BONE: Color = Color::srgb(0.91, 0.87, 0.79);
pub const DIM: Color = Color::srgb(0.66, 0.62, 0.55);
pub const FAINT: Color = Color::srgb(0.45, 0.42, 0.38);
pub const GOLD: Color = Color::srgb(0.88, 0.70, 0.40);
pub const EMBER: Color = Color::srgb(1.0, 0.56, 0.22);
pub const TEAL: Color = Color::srgb(0.38, 0.88, 0.80);
pub const COLD: Color = Color::srgb(0.50, 0.68, 0.98);
pub const BLOOD: Color = Color::srgb(0.95, 0.32, 0.24);
pub const LEAF: Color = Color::srgb(0.58, 0.82, 0.46);

/// The one switch between desk and hand, and the size of everything.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Form {
    /// Played with fingers.
    pub touch: bool,
    /// The window in pixels of the design.
    pub size: Vec2,
    /// Logical pixels of the window for one of the design.
    pub scale: f32,
    /// Real pixels for one of the design.
    pub dots: f32,
}

impl Default for Form {
    fn default() -> Self {
        Self::of(Vec2::new(1920.0, 1080.0), 1.0, false)
    }
}

impl Form {
    pub fn of(window: Vec2, density: f32, touch: bool) -> Self {
        let window = window.max(Vec2::splat(1.0));
        let scale = if touch {
            // Everything has its place on a phone of 844 by 390, and so on whatever is larger.
            let fit = (window.min_element() / 390.0).min(window.max_element() / 844.0);
            fit.clamp(0.8, 1.7)
        } else {
            // Smaller windows get a little less than their share taken away.
            let high = window.y / 1080.0;
            let fit = if high < 1.0 {
                1.0 - (1.0 - high) * 0.6
            } else {
                high
            };
            fit.min(window.x / 1180.0)
        };
        Self {
            touch,
            size: window / scale,
            scale,
            dots: scale * density,
        }
    }

    pub fn tall(&self) -> bool {
        self.size.y > self.size.x
    }

    /// Where the free part of the picture begins: in the upright window of a phone the bars,
    /// the signs of the pages and the map fill the upper edge.
    pub fn sky(&self) -> f32 {
        if self.touch && self.tall() {
            150.0
        } else {
            0.0
        }
    }

    /// The room above the middle for something that is at most this wide: where it begins, and
    /// how wide it may be. On a phone that lies the bars and the signs of the pages stand beside
    /// it.
    pub fn above(&self, most: f32) -> (f32, f32) {
        let (from, to) = match (self.touch, self.tall()) {
            (true, false) => (236.0, self.size.x - 292.0),
            (true, true) => (44.0, self.size.x - 44.0),
            (false, _) => (0.0, self.size.x),
        };
        let wide = most.min(to - from);
        ((from + to - wide) / 2.0, wide)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Text,
    Strong,
    Title,
}

/// How words are written.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub face: Face,
    pub size: f32,
    pub colour: Color,
    pub halo: f32,
    pub justify: Justify,
    pub wrap: bool,
}

impl Ink {
    const fn new(face: Face, size: f32) -> Self {
        Self {
            face,
            size,
            colour: BONE,
            halo: 0.0,
            justify: Justify::Left,
            wrap: true,
        }
    }

    pub const fn text(size: f32) -> Self {
        Self::new(Face::Text, size)
    }

    pub const fn strong(size: f32) -> Self {
        Self::new(Face::Strong, size)
    }

    pub const fn title(size: f32) -> Self {
        Self::new(Face::Title, size)
    }

    pub const fn of(mut self, colour: Color) -> Self {
        self.colour = colour;
        self
    }

    /// Stands on the world: a thick soft dark edge keeps it readable.
    pub const fn lit(mut self) -> Self {
        self.halo = 1.0;
        self
    }

    pub const fn centred(mut self) -> Self {
        self.justify = Justify::Center;
        self
    }

    pub const fn one_line(mut self) -> Self {
        self.wrap = false;
        self
    }
}

/// Words ready to be spawned.
pub type Written = (Text, TextFont, TextColor, LineHeight, TextLayout, Halo);

/// A picture of bronze ready to be spawned.
pub type Framed = (Node, MaterialNode<Frames>, Feed);

#[derive(Deserialize)]
struct Lying {
    rect: (f32, f32, f32, f32),
    size: (f32, f32),
    pad: f32,
    cut: (f32, f32, f32, f32),
    /// Between corners of this size other pieces lie in the picture.
    hollow: f32,
    spots: HashMap<String, (f32, f32, f32)>,
}

pub struct Piece {
    pub index: usize,
    pub size: Vec2,
    pub pad: f32,
    spots: HashMap<String, Vec3>,
}

impl Piece {
    /// A named place on a piece: x, y from its upper left corner, and a radius.
    pub fn spot(&self, name: &str) -> Vec3 {
        *self
            .spots
            .get(name)
            .unwrap_or_else(|| panic!("no spot {name}"))
    }
}

#[derive(Deserialize)]
struct Drawn {
    skills: Vec<String>,
    things: Vec<String>,
    signs: Vec<String>,
}

/// Everybody who speaks and has a face.
pub(super) const FACES: [&str; 12] = [
    "edda", "vey", "watchman", "captain", "sutler", "bound_1", "bound_2", "bound_3", "malrec",
    "vhal", "vesper", "nyxara",
];

/// Columns of the atlases.
const SKILL_COLUMNS: usize = 8;
const THING_COLUMNS: usize = 8;
const SIGN_COLUMNS: usize = 16;
/// Pixels of a sign in its atlas.
const SIGN: f32 = 96.0;

/// Which liquid or fire something is filled with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fill {
    Life,
    Fury,
    Malice,
    Arcana,
    Soul,
    Learning,
    Ward,
}

impl Fill {
    pub const ALL: [Self; 7] = [
        Self::Life,
        Self::Fury,
        Self::Malice,
        Self::Arcana,
        Self::Soul,
        Self::Learning,
        Self::Ward,
    ];

    fn humour(self) -> Humour {
        let of = |deep: [f32; 3], body: [f32; 3], light: [f32; 3]| {
            let [deep, body, light] = [deep, body, light].map(|c| Vec3::from_array(c).extend(1.0));
            Humour { deep, body, light }
        };
        match self {
            Self::Life => of(
                [0.0120, 0.0002, 0.0006],
                [0.260, 0.0035, 0.0050],
                [1.00, 0.085, 0.030],
            ),
            Self::Fury => of(
                [0.0150, 0.0024, 0.0002],
                [0.310, 0.0700, 0.0040],
                [1.00, 0.430, 0.070],
            ),
            Self::Malice => of(
                [0.0060, 0.0008, 0.0120],
                [0.110, 0.0160, 0.2000],
                [0.62, 0.240, 1.000],
            ),
            Self::Arcana => of(
                [0.0006, 0.0022, 0.0170],
                [0.012, 0.0580, 0.3200],
                [0.16, 0.520, 1.000],
            ),
            Self::Soul => of(
                [0.0003, 0.0060, 0.0062],
                [0.006, 0.1350, 0.1220],
                [0.22, 0.980, 0.820],
            ),
            Self::Learning => of(
                [0.110, 0.045, 0.006],
                [0.620, 0.330, 0.070],
                [1.00, 0.820, 0.420],
            ),
            Self::Ward => of(
                [0.120, 0.085, 0.030],
                [0.700, 0.560, 0.300],
                [1.00, 0.920, 0.700],
            ),
        }
    }
}

/// Everything the interface is made of.
#[derive(Resource)]
pub struct Look {
    dots: f32,
    text: Handle<Font>,
    strong: Handle<Font>,
    title: Handle<Font>,
    frames: Handle<Frames>,
    pieces: HashMap<String, Piece>,
    pub skills: Handle<Icons>,
    pub things: Handle<Icons>,
    skill_names: Vec<String>,
    thing_names: Vec<String>,
    signs: Handle<Image>,
    sign_names: Vec<String>,
    orbs: HashMap<Fill, Handle<Orb>>,
    gauges: HashMap<Fill, Handle<Gauge>>,
    pub veil: Handle<Veil>,
    /// A page that somebody has written.
    pub leaf: Handle<Image>,
    /// What the map is drawn on.
    pub sheet: Handle<Image>,
    drawings: HashMap<String, Handle<Image>>,
    faces: HashMap<&'static str, Handle<Image>>,
    heroes: [Handle<Image>; 4],
    /// Pictures that still have to get their smaller versions.
    raw: Vec<Handle<Image>>,
}

/// Where the glass behind a border begins and how much of its corners is cut.
fn glass_of(name: &str) -> (f32, f32) {
    match name {
        "panel" => (30.0, 12.0),
        "card" => (19.0, 12.0),
        "niche" => (26.0, 0.0),
        "gauge" => (14.0, 9.0),
        _ => (15.0, 6.0),
    }
}

impl FromWorld for Look {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>().clone();
        // The title has to be there soon; what only the pages show may take its time.
        let picture = |name: &str| server.load(format!("images/ui/{name}.webp"));
        let page_picture = |name: &str| server.load(format!("images/pages/{name}.webp"));
        let mut table = FrameTable {
            rect: [Vec4::ZERO; PIECES],
            cut: [Vec4::ZERO; PIECES],
            more: [Vec4::ZERO; PIECES],
        };
        let mut lying: Vec<(String, Lying)> = load_ron::<HashMap<String, Lying>>("ui_frames.ron")
            .into_iter()
            .collect();
        lying.sort_by(|a, b| a.0.cmp(&b.0));
        assert!(lying.len() <= PIECES, "the shader knows {PIECES} pieces");
        let mut pieces = HashMap::new();
        for (index, (name, piece)) in lying.into_iter().enumerate() {
            let texels = piece.rect.2 / (piece.size.0 + 2.0 * piece.pad);
            let inner = |side: f32| {
                if side > 0.0 {
                    (side + piece.pad) * texels
                } else {
                    0.0
                }
            };
            let (left, top, right, bottom) = piece.cut;
            let (inset, corner) = glass_of(&name);
            table.rect[index] = Vec4::from(piece.rect);
            table.cut[index] = Vec4::new(inner(left), inner(top), inner(right), inner(bottom));
            table.more[index] = Vec4::new(inset, corner, texels, piece.hollow);
            let spots = piece.spots.into_iter().map(|(k, v)| (k, Vec3::from(v)));
            pieces.insert(
                name,
                Piece {
                    index,
                    size: Vec2::from(piece.size),
                    pad: piece.pad,
                    spots: spots.collect(),
                },
            );
        }
        let atlas = picture("frames");
        let skills = picture("skills");
        let things = page_picture("things");
        let signs = picture("signs");
        let drawn: Drawn = load_ron("ui_icons.ron");
        let grid = |names: &[String], columns: usize, kind: f32| {
            let rows = names.len().div_ceil(columns).max(1);
            Vec4::new(columns as f32, rows as f32, 0.97, kind)
        };
        let (skill_grid, thing_grid) = (
            grid(&drawn.skills, SKILL_COLUMNS, 0.0),
            grid(&drawn.things, THING_COLUMNS, 1.0),
        );
        // Drawn maps hold numbers, not colours.
        let charts: HashMap<String, (f32, f32, f32, f32)> = load_ron("ui_charts.ron");
        let drawing = |name: &String| {
            let plain = |settings: &mut ImageLoaderSettings| settings.is_srgb = false;
            let load = server.load_builder().with_settings(plain);
            (
                name.clone(),
                load.load(format!("images/pages/chart_{name}.webp")),
            )
        };
        let drawings: HashMap<String, Handle<Image>> = charts.keys().map(drawing).collect();
        // The title needs the first two.
        let mut raw = vec![atlas.clone(), signs.clone(), skills.clone(), things.clone()];
        raw.extend(drawings.values().cloned());
        let mut add = |grid, atlas| {
            world
                .resource_mut::<Assets<Icons>>()
                .add(Icons { grid, atlas })
        };
        let (skills, things) = (add(skill_grid, skills), add(thing_grid, things));
        let frames = world
            .resource_mut::<Assets<Frames>>()
            .add(Frames { table, atlas });
        let orbs = Fill::ALL.map(|fill| {
            let colours = fill.humour();
            let orb = world.resource_mut::<Assets<Orb>>().add(Orb { colours });
            (fill, orb)
        });
        let gauges = Fill::ALL.map(|fill| {
            let colours = fill.humour();
            let gauge = world.resource_mut::<Assets<Gauge>>().add(Gauge { colours });
            (fill, gauge)
        });
        let veil = world
            .resource_mut::<Assets<Veil>>()
            .add(Veil { tint: Vec4::ONE });
        Self {
            dots: 1.0,
            text: server.load("fonts/text.ttf"),
            strong: server.load("fonts/strong.ttf"),
            title: server.load("fonts/title.ttf"),
            frames,
            pieces,
            skills,
            things,
            skill_names: drawn.skills,
            thing_names: drawn.things,
            signs,
            sign_names: drawn.signs,
            orbs: orbs.into(),
            gauges: gauges.into(),
            veil,
            leaf: page_picture("leaf"),
            sheet: page_picture("sheet"),
            drawings,
            faces: FACES
                .map(|who| (who, page_picture(&format!("face_{who}"))))
                .into(),
            heroes: ClassId::ALL.map(|class| {
                let class = format!("{class:?}").to_lowercase();
                picture(&format!("hero_{class}"))
            }),
            raw,
        }
    }
}

impl Look {
    pub fn write(&self, ink: Ink, words: impl Into<String>) -> Written {
        let font = match ink.face {
            Face::Text => &self.text,
            Face::Strong => &self.strong,
            Face::Title => &self.title,
        };
        (
            Text::new(words),
            TextFont {
                font: FontSource::Handle(font.clone()),
                font_size: FontSize::Px(ink.size),
                ..default()
            },
            TextColor(ink.colour),
            LineHeight::RelativeToFont(if ink.wrap { 1.42 } else { 1.2 }),
            TextLayout::new(
                ink.justify,
                if ink.wrap {
                    LineBreak::WordBoundary
                } else {
                    LineBreak::NoWrap
                },
            ),
            Halo {
                reach: (1.4 + ink.size * 0.055).min(4.0),
                dark: ink.halo,
            },
        )
    }

    /// Words that fill their lines evenly in a room as wide as this. For a column: in a row they
    /// would count as one line high, there `told_row` keeps the row from growing.
    pub fn told(&self, ink: Ink, words: &str, room: f32) -> (Node, Written) {
        let place = Node {
            max_width: Val::Px(even(words, ink.size, room)),
            ..default()
        };
        (place, self.write(ink, words))
    }

    /// The paper under what is written on a leaf, as large as the leaf.
    pub fn paper(&self) -> (Node, ImageNode) {
        // Otherwise it would keep the shape of its picture.
        let paper = ImageNode::new(self.leaf.clone()).with_mode(NodeImageMode::Stretch);
        (middle(), paper)
    }

    pub fn known(&self, name: &str) -> &Piece {
        self.pieces
            .get(name)
            .unwrap_or_else(|| panic!("no frame {name}"))
    }

    fn feed(&self, piece: &Piece, glass: f32) -> Feed {
        Feed([
            1.0,
            piece.index as f32,
            self.dots,
            1.0,
            1.0,
            1.0,
            1.0,
            glass,
        ])
    }

    /// Bronze around the node it is put into, behind everything else in it.
    pub fn frame(&self, name: &str) -> Framed {
        self.glass(name, 0.0)
    }

    /// Bronze with ends, drawn as thick as its node is high: so the ends keep their shape.
    pub fn plate(&self, name: &str, high: f32) -> Framed {
        let (mut node, material, mut feed) = self.frame(name);
        let piece = self.known(name);
        let k = high / piece.size.y;
        let out = Val::Px(-piece.pad * k);
        (node.left, node.right) = (out, out);
        (node.top, node.bottom) = (out, out);
        feed.0[2] *= k;
        (node, material, feed)
    }

    /// A frame with black glass inside; `solid` says how much of the world it hides.
    pub fn glass(&self, name: &str, solid: f32) -> Framed {
        let piece = self.known(name);
        let node = Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-piece.pad),
            right: Val::Px(-piece.pad),
            top: Val::Px(-piece.pad),
            bottom: Val::Px(-piece.pad),
            ..default()
        };
        (
            node,
            MaterialNode(self.frames.clone()),
            self.feed(piece, solid),
        )
    }

    /// A frame that is only half there, for what waits to be pointed at.
    pub fn faint(&self, name: &str, there: f32, solid: f32) -> Framed {
        let (node, material, mut feed) = self.glass(name, solid);
        feed.0[0] = there;
        (node, material, feed)
    }

    /// A piece in its own shape, `k` times its size, its middle on a point of the node it is put
    /// into.
    pub fn scaled(&self, name: &str, middle: Vec2, k: f32) -> Framed {
        let piece = self.known(name);
        let size = (piece.size + 2.0 * piece.pad) * k;
        let corner = middle - size / 2.0;
        (
            spot(corner.x, corner.y, size.x, size.y),
            MaterialNode(self.frames.clone()),
            self.feed(piece, 0.0),
        )
    }

    /// Bronze that stands out over the node it is put into by `over` on every side.
    pub fn rim(&self, name: &str, over: Vec2) -> Framed {
        let (mut node, material, feed) = self.frame(name);
        let out = over + self.known(name).pad;
        (node.left, node.right) = (Val::Px(-out.x), Val::Px(-out.x));
        (node.top, node.bottom) = (Val::Px(-out.y), Val::Px(-out.y));
        (node, material, feed)
    }

    /// The number by which the shader knows a piece.
    pub fn index(&self, name: &str) -> f32 {
        self.known(name).index as f32
    }

    /// A carved sign, tinted.
    pub fn sign(&self, name: &str, size: f32, colour: Color) -> (Node, ImageNode) {
        let node = Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        };
        (node, self.sign_image(name, colour))
    }

    pub fn sign_image(&self, name: &str, colour: Color) -> ImageNode {
        let index = self
            .sign_names
            .iter()
            .position(|sign| sign == name)
            .unwrap_or_else(|| panic!("no sign {name}"));
        let corner = Vec2::new((index % SIGN_COLUMNS) as f32, (index / SIGN_COLUMNS) as f32) * SIGN;
        ImageNode {
            color: colour,
            image: self.signs.clone(),
            rect: Some(Rect::from_corners(corner, corner + SIGN)),
            ..default()
        }
    }

    /// The drawn map of a place.
    pub fn drawing(&self, name: &str) -> Handle<Image> {
        self.drawings[name].clone()
    }

    /// The face of somebody who speaks.
    pub fn face(&self, who: &str) -> Option<Handle<Image>> {
        self.faces.get(who).cloned()
    }

    #[cfg(test)]
    pub fn has_sign(&self, name: &str) -> bool {
        self.sign_names.iter().any(|sign| sign == name)
    }

    /// Where the picture of a skill (or of a first strike, `<figure>_basic`) lies.
    pub fn skill_index(&self, id: &str) -> f32 {
        place_of(&self.skill_names, id)
    }

    pub fn thing_index(&self, id: &str) -> f32 {
        place_of(&self.thing_names, id)
    }

    pub fn orb(&self, fill: Fill) -> MaterialNode<Orb> {
        MaterialNode(self.orbs[&fill].clone())
    }

    pub fn gauge(&self, fill: Fill) -> MaterialNode<Gauge> {
        MaterialNode(self.gauges[&fill].clone())
    }

    pub fn resize(&mut self, dots: f32) {
        self.dots = dots;
    }

    /// The portrait of a class.
    pub fn hero(&self, class: ClassId) -> Handle<Image> {
        self.heroes[class as usize].clone()
    }

    fn fonts(&self) -> [&Handle<Font>; 3] {
        [&self.text, &self.strong, &self.title]
    }

    /// Whether letters can be written yet.
    pub fn can_write(&self, server: &AssetServer) -> bool {
        self.fonts().into_iter().all(|font| server.is_loaded(font))
    }

    /// What the title is made of.
    pub fn for_title(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        let fonts = self.fonts().map(|font| font.clone().untyped());
        let pictures = self.raw[..2].iter().chain(&self.heroes);
        fonts
            .into_iter()
            .chain(pictures.cloned().map(Handle::untyped))
    }

    /// What only the play and its pages show.
    pub fn for_pages(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        let paper = [&self.leaf, &self.sheet];
        let pictures = self.raw[2..].iter().chain(paper);
        let all = pictures.chain(self.faces.values()).cloned();
        all.map(Handle::untyped)
    }
}

fn place_of(names: &[String], id: &str) -> f32 {
    names
        .iter()
        .position(|name| name == id)
        .unwrap_or_else(|| panic!("no picture of {id}")) as f32
}

/// Pictures of the interface get smaller versions of themselves, so that they stay smooth
/// in small windows.
pub fn refine(
    mut events: MessageReader<AssetEvent<Image>>,
    look: Res<Look>,
    mut images: ResMut<Assets<Image>>,
    mut frames: ResMut<Assets<Frames>>,
    mut icons: ResMut<Assets<Icons>>,
    mut charts: ResMut<Assets<Chart>>,
) {
    for event in events.read() {
        let AssetEvent::LoadedWithDependencies { id } = event else {
            continue;
        };
        if !look.raw.iter().any(|picture| picture.id() == *id) {
            continue;
        }
        if let Some(mut image) = images.get_mut(*id) {
            shrink(&mut image);
        }
        // What was bound with the old picture is bound again.
        frames.iter_mut().for_each(drop);
        icons.iter_mut().for_each(drop);
        charts.iter_mut().for_each(drop);
    }
}

/// How many times a picture is halved.
const SMALLER: u32 = 3;

fn shrink(image: &mut Image) {
    let (mut wide, mut high) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_mut() else {
        return;
    };
    let mut level = data.clone();
    for _ in 0..SMALLER {
        let (w, h) = (wide / 2, high / 2);
        let mut next = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let at = |dx: usize, dy: usize| {
                    let i = ((y * 2 + dy) * wide + x * 2 + dx) * 4;
                    [level[i], level[i + 1], level[i + 2], level[i + 3]].map(u32::from)
                };
                let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                let solid: u32 = four.iter().map(|p| p[3]).sum();
                for c in 0..3 {
                    // What is not there gives no colour.
                    let sum: u32 = four.iter().map(|p| p[c] * p[3]).sum();
                    let plain: u32 = four.iter().map(|p| p[c]).sum();
                    next.push(sum.checked_div(solid).unwrap_or(plain / 4) as u8);
                }
                next.push((solid / 4) as u8);
            }
        }
        data.extend_from_slice(&next);
        (level, wide, high) = (next, w, h);
    }
    image.texture_descriptor.mip_level_count = SMALLER + 1;
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
}

// ---- nodes

/// Something that lies at a fixed place of its parent.
pub fn spot(left: f32, top: f32, wide: f32, high: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(wide),
        height: Val::Px(high),
        ..default()
    }
}

/// A square around a point.
pub fn around(middle: Vec2, half: f32) -> Node {
    spot(middle.x - half, middle.y - half, half * 2.0, half * 2.0)
}

pub fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(gap),
        ..default()
    }
}

pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(gap),
        ..default()
    }
}

/// A row for words that fill their lines evenly, beside something that takes this much of the
/// room.
pub fn told_row(words: &str, size: f32, room: f32, beside: f32, gap: f32) -> Node {
    Node {
        align_items: AlignItems::FlexStart,
        max_width: Val::Px(beside + even(words, size, room - beside)),
        ..row(gap)
    }
}

/// How long some words are in one line, guessed from their signs: right to about a twentieth.
fn long(words: &str, size: f32) -> f32 {
    let one = |sign| match sign {
        ' ' | '·' => 0.27,
        _ if sign as u32 > 0x2E80 => 1.0,
        _ => 0.53,
    };
    words.chars().map(one).sum::<f32>() * size
}

/// Width in which some words fill their lines evenly, so that none is left over with a single
/// sign. Two lines of Chinese part at a pause, if there is one near the middle, not in a word.
pub fn even(words: &str, size: f32, wide: f32) -> f32 {
    // Words are longer than signs, and how long is only guessed: with too little room they would
    // take a line more than they need.
    let chinese = words.chars().any(|sign| sign as u32 > 0x2E80);
    let (guess, spare) = if chinese { (0.0, 1.0) } else { (0.08, 1.5) };
    let whole = long(words, size);
    let lines = (whole / wide - guess).ceil().max(1.0);
    let pause = words
        .match_indices(['，', '。', '；', '：', '！', '？'])
        .map(|(at, pause)| long(&words[..at + pause.len()], size) + size * 0.3)
        .find(|first| (whole * 0.5..wide.min(whole * 0.7)).contains(first));
    match pause {
        Some(first) if lines == 2.0 => first,
        _ => (whole / lines * 1.04 + size * spare).min(wide),
    }
}

/// A line of things with dots between them, broken at a dot where it gets too long for its
/// room, so that no dot is left at the end of a line.
pub fn at_dots(words: &str, size: f32, wide: f32) -> String {
    let mut lines: Vec<String> = Vec::new();
    for part in words.split(" · ") {
        let longer = lines.last().map(|line| format!("{line} · {part}"));
        match longer.filter(|line| long(line, size) * 1.05 < wide) {
            Some(longer) => *lines.last_mut().expect("it was made longer") = longer,
            None => lines.push(part.to_string()),
        }
    }
    lines.join("\n")
}

/// A dark breath behind words on the world, without edges.
pub fn haze(dark: f32, soft: f32) -> BoxShadow {
    let night = Color::srgba(0.006, 0.007, 0.012, dark);
    BoxShadow::new(night, Val::ZERO, Val::ZERO, Val::ZERO, Val::Px(soft))
}

/// Fills its parent and puts what it holds into the middle.
pub fn middle() -> Node {
    Node {
        position_type: PositionType::Absolute,
        // Without these it would start inside the padding of its parent.
        left: Val::ZERO,
        top: Val::ZERO,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_sign_is_left_alone_on_the_last_line() {
        // 36 signs, where 35 fit into a line.
        let words = "三".repeat(36);
        let wide = even(&words, 20.0, 700.0);
        assert!((360.0..420.0).contains(&wide), "{wide}");
        assert!(even("三道封印。", 20.0, 700.0) < 130.0);
    }

    #[test]
    fn two_lines_part_at_a_pause() {
        // 13 signs up to the comma past the middle, 8 behind it.
        let words = "钟声停了。井边的灯还亮着，有人在等你回去。";
        let wide = even(words, 20.0, 340.0);
        assert!((260.0..280.0).contains(&wide), "{wide}");
        // In one line there is nothing to part.
        assert!(even(words, 20.0, 700.0) > 420.0);
    }

    #[test]
    fn no_dot_is_left_at_the_end_of_a_line() {
        let ring = "Legendary · Moonseal Ring · Level 12";
        assert_eq!(at_dots(ring, 15.0, 400.0), ring);
        assert_eq!(
            at_dots(ring, 15.0, 220.0),
            "Legendary · Moonseal Ring\nLevel 12"
        );
        let worn = format!("Worn now · {ring}");
        assert_eq!(
            at_dots(&worn, 15.0, 220.0),
            "Worn now · Legendary\nMoonseal Ring · Level 12"
        );
        let ring = "穿戴中 · 稀有 · 月纹指环 · 12 级";
        assert_eq!(at_dots(ring, 15.0, 234.0), ring);
    }
}
