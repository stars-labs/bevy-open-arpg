//! What the interface draws with: materials whose nodes carry numbers of their own, fading
//! of whole branches, soft halos and gilded letters. All of it happens on the way to the
//! graphics card, so that a frame that moves costs no new layout and no new material.

use bevy::ecs::system::SystemParam;
use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::render::sync_world::TemporaryRenderEntity;
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use bevy::shader::ShaderRef;
use bevy::sprite::BorderRect;
use bevy::text::TextLayoutInfo;
use bevy::ui::{
    CalculatedClip, ComputedNode, ComputedStackIndex, ComputedUiTargetCamera, UiGlobalTransform,
};
use bevy::ui_render::box_shadow::ExtractedBoxShadows;
use bevy::ui_render::{
    ExtractedGlyph, ExtractedUiItem, ExtractedUiMaterialNodes, ExtractedUiNode, ExtractedUiNodes,
    RenderUiSystems, UiCameraMap, UiMaterialPlugin, stack_z_offsets,
};

pub fn plugin(app: &mut App) {
    app.add_plugins((
        kind::<Frames>,
        kind::<Icons>,
        kind::<Orb>,
        kind::<Gauge>,
        kind::<Veil>,
        kind::<Chart>,
        kind::<Scene>,
    ));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(
            ExtractSchedule,
            (
                halo.in_set(RenderUiSystems::ExtractTextShadows),
                fade_shadows.after(RenderUiSystems::ExtractBoxShadows),
                (gild, fade)
                    .chain()
                    .after(RenderUiSystems::ExtractText)
                    .after(RenderUiSystems::ExtractTextShadows)
                    .after(RenderUiSystems::ExtractImages)
                    .after(RenderUiSystems::ExtractBorders)
                    .after(RenderUiSystems::ExtractBackgrounds),
            ),
        );
    }
}

fn kind<M: UiMaterial>(app: &mut App)
where
    M::Data: PartialEq + Eq + std::hash::Hash + Clone,
{
    app.add_plugins(UiMaterialPlugin::<M>::default());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(
            ExtractSchedule,
            feed::<M>.after(RenderUiSystems::ExtractBackgrounds),
        );
    }
}

/// The numbers a node hands to its shader. The first one is always how solid it is.
/// They arrive as `border_widths` and `border_radius`, which no material here needs.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Feed(pub [f32; 8]);

impl Default for Feed {
    fn default() -> Self {
        Self([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
    }
}

/// How solid a node is, together with everything in it.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fade(pub f32);

/// A thick soft dark edge around letters that stand on the world.
#[derive(Component, Clone, Copy, Debug)]
pub struct Halo {
    /// How far it reaches, in pixels of the design.
    pub reach: f32,
    pub dark: f32,
}

/// Letters that change their colour from top to bottom, like leaf gold.
#[derive(Component, Clone, Copy, Debug)]
pub struct Gilt {
    pub top: LinearRgba,
    pub middle: LinearRgba,
    pub bottom: LinearRgba,
}

/// Bronze from the atlas of the frames, some of it with glass behind.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Frames {
    #[uniform(0)]
    pub table: FrameTable,
    #[texture(1)]
    #[sampler(2)]
    pub atlas: Handle<Image>,
}

pub const PIECES: usize = 64;

#[derive(ShaderType, Clone)]
pub struct FrameTable {
    /// Where a piece lies in the atlas, in texels.
    pub rect: [Vec4; PIECES],
    /// Its borders in texels: left, top, right, bottom.
    pub cut: [Vec4; PIECES],
    /// Of the glass behind it, in pixels of the design: how far in from the outer edge, how
    /// much of its corners is cut; then texels per pixel of the design.
    pub more: [Vec4; PIECES],
}

impl UiMaterial for Frames {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_frame.wgsl".into()
    }
}

/// Icons of an atlas, round or square, with waiting, want of power, light.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Icons {
    /// Columns, rows, share of a cell that is used, kind (0 paintings, 1 things, 2 signs).
    #[uniform(0)]
    pub grid: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub atlas: Handle<Image>,
}

impl UiMaterial for Icons {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_icon.wgsl".into()
    }
}

/// A ball of glass with something in it.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Orb {
    #[uniform(0)]
    pub colours: Humour,
}

#[derive(ShaderType, Clone, Copy)]
pub struct Humour {
    pub deep: Vec4,
    pub body: Vec4,
    pub light: Vec4,
}

impl UiMaterial for Orb {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_orb.wgsl".into()
    }
}

/// A bar that fills.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Gauge {
    #[uniform(0)]
    pub colours: Humour,
}

impl UiMaterial for Gauge {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_gauge.wgsl".into()
    }
}

/// What lies over the whole picture: wounds, low life, the dark under a page.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Veil {
    #[uniform(0)]
    pub tint: Vec4,
}

impl UiMaterial for Veil {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_veil.wgsl".into()
    }
}

/// The map of a chapter, round beside the play or as a drawing on parchment.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Chart {
    /// Left upper corner of the drawn land and its size, in metres.
    #[uniform(0)]
    pub land: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub drawing: Handle<Image>,
    /// What the hero has seen.
    #[texture(3)]
    #[sampler(4)]
    pub seen: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub sheet: Handle<Image>,
}

impl UiMaterial for Chart {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_chart.wgsl".into()
    }
}

/// A painting that lives: fog, sparks, light, a little depth.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct Scene {
    /// Width over height of the painting; how far to the right that lies which must stay in
    /// the picture; how many sparks; how much fog.
    #[uniform(0)]
    pub about: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub painting: Handle<Image>,
    /// Red: how near; green: where fire is; blue: where fog may drift.
    #[texture(3)]
    #[sampler(4)]
    pub depth: Handle<Image>,
}

impl UiMaterial for Scene {
    fn fragment_shader() -> ShaderRef {
        "shaders/ui_scene.wgsl".into()
    }
}

/// Looks up how solid a node is, with all that lies above it in the tree.
#[derive(SystemParam)]
struct Fading<'w, 's> {
    fades: Query<'w, 's, &'static Fade>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl Fading<'_, '_> {
    fn none(&self) -> bool {
        self.fades.iter().all(|fade| fade.0 >= 1.0)
    }

    fn of(&self, node: Entity) -> f32 {
        std::iter::successors(Some(node), |node| {
            self.parents.get(*node).ok().map(ChildOf::parent)
        })
        .filter_map(|node| self.fades.get(node).ok())
        .map(|fade| fade.0)
        .product()
    }
}

fn feed<M: UiMaterial>(
    mut nodes: ResMut<ExtractedUiMaterialNodes<M>>,
    feeds: Extract<Query<&Feed>>,
    fading: Extract<Fading>,
) {
    let solid = fading.none();
    for node in &mut nodes.uinodes {
        let entity = node.main_entity.id();
        let mut own = feeds.get(entity).copied().unwrap_or_default().0;
        if !solid {
            own[0] *= fading.of(entity);
        }
        node.border = BorderRect {
            min_inset: Vec2::new(own[0], own[1]),
            max_inset: Vec2::new(own[2], own[3]),
        };
        node.border_radius = [own[4], own[5], own[6], own[7]];
    }
}

fn fade(mut nodes: ResMut<ExtractedUiNodes>, fading: Extract<Fading>) {
    if fading.none() {
        return;
    }
    let ExtractedUiNodes { uinodes, glyphs } = &mut *nodes;
    let mut last = (Entity::PLACEHOLDER, 1.0);
    for node in uinodes {
        let entity = node.main_entity.id();
        if last.0 != entity {
            last = (entity, fading.of(entity));
        }
        match &mut node.item {
            ExtractedUiItem::Node { color, .. } => color.alpha *= last.1,
            ExtractedUiItem::Glyphs { range } => {
                for glyph in &mut glyphs[range.clone()] {
                    glyph.color.alpha *= last.1;
                }
            }
        }
    }
}

/// The dark behind words goes with them.
fn fade_shadows(mut shadows: ResMut<ExtractedBoxShadows>, fading: Extract<Fading>) {
    if fading.none() {
        return;
    }
    for shadow in &mut shadows.box_shadows {
        shadow.color.alpha *= fading.of(shadow.main_entity.id());
    }
}

/// Two rings of faint copies make an edge that is thick and still soft.
const RINGS: [(f32, usize, f32); 2] = [(0.5, 6, 0.34), (1.0, 10, 0.17)];

type Letters = (
    Entity,
    &'static ComputedNode,
    &'static ComputedStackIndex,
    &'static UiGlobalTransform,
    &'static ComputedUiTargetCamera,
    &'static InheritedVisibility,
    Option<&'static CalculatedClip>,
    &'static TextLayoutInfo,
    &'static Halo,
);

fn halo(
    mut commands: Commands,
    mut nodes: ResMut<ExtractedUiNodes>,
    texts: Extract<Query<Letters>>,
    cameras: Extract<UiCameraMap>,
) {
    let mut cameras = cameras.get_mapper();
    for (entity, node, stack, place, target, visible, clip, layout, halo) in &texts {
        if halo.dark <= 0.0 || !visible.get() || node.is_empty() {
            continue;
        }
        let Some(camera) = cameras.map(target) else {
            continue;
        };
        let transform = Affine2::from(*place) * Affine2::from_translation(node.content_box().min);
        let reach = halo.reach / node.inverse_scale_factor();
        let mut start = nodes.glyphs.len();
        for (i, glyph) in layout.glyphs.iter().enumerate() {
            for (share, count, dark) in RINGS {
                for k in 0..count {
                    let way = Vec2::from_angle(k as f32 / count as f32 * std::f32::consts::TAU);
                    nodes.glyphs.push(ExtractedGlyph {
                        color: LinearRgba::new(0.0, 0.0, 0.004, dark * halo.dark),
                        translation: glyph.position + way * reach * share,
                        rect: glyph.atlas_info.rect,
                    });
                }
            }
            let last = layout
                .glyphs
                .get(i + 1)
                .is_none_or(|next| next.atlas_info.texture != glyph.atlas_info.texture);
            if last {
                let end = nodes.glyphs.len();
                nodes.uinodes.push(ExtractedUiNode {
                    transform,
                    z_order: stack.0 as f32 + stack_z_offsets::TEXT - 0.001,
                    render_entity: commands.spawn(TemporaryRenderEntity).id(),
                    image: glyph.atlas_info.texture,
                    clip: clip.map(|clip| clip.clip),
                    extracted_camera_entity: camera,
                    item: ExtractedUiItem::Glyphs { range: start..end },
                    main_entity: entity.into(),
                });
                start = end;
            }
        }
    }
}

/// Cuts letters into bands and gives each its colour.
fn gild(mut nodes: ResMut<ExtractedUiNodes>, gilded: Extract<Query<(&Gilt, &TextLayoutInfo)>>) {
    if gilded.is_empty() {
        return;
    }
    const BANDS: usize = 9;
    let ExtractedUiNodes { uinodes, glyphs } = &mut *nodes;
    for node in uinodes {
        let ExtractedUiItem::Glyphs { range } = &mut node.item else {
            continue;
        };
        let Ok((gilt, layout)) = gilded.get(node.main_entity.id()) else {
            continue;
        };
        if glyphs[range.clone()]
            .iter()
            .all(|glyph| is_dark(glyph.color))
        {
            continue;
        }
        let height = layout.size.y.max(1.0);
        let start = glyphs.len();
        for i in range.clone() {
            let (color, middle, rect) = (glyphs[i].color, glyphs[i].translation, glyphs[i].rect);
            let rows = rect.height();
            let mut from = 0.0;
            for band in 1..=BANDS {
                let to = (rows * band as f32 / BANDS as f32).round();
                if to <= from {
                    continue;
                }
                let part = Rect::new(rect.min.x, rect.min.y + from, rect.max.x, rect.min.y + to);
                let translation = middle + Vec2::new(0.0, (from + to - rows) / 2.0);
                let share = (translation.y / height).clamp(0.0, 1.0);
                let mut shade = if share < 0.5 {
                    gilt.top.mix(&gilt.middle, share * 2.0)
                } else {
                    gilt.middle.mix(&gilt.bottom, share * 2.0 - 1.0)
                };
                shade.alpha = color.alpha;
                glyphs.push(ExtractedGlyph {
                    color: shade,
                    translation,
                    rect: part,
                });
                from = to;
            }
        }
        *range = start..glyphs.len();
    }
}

/// The copies of a halo stay black.
fn is_dark(color: LinearRgba) -> bool {
    color.red + color.green + color.blue < 0.05
}
