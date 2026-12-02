//! `SpecialModelRenderer`s: items drawn with entity models (chests, shulker
//! boxes, banners, heads, shields, tridents, decorated pots, conduits, bells,
//! books and copper golem statues). Each submits its model at the layer pose
//! as vanilla's `submit` does (no block-entity placement transform) and
//! reports `getExtents` over the same posed parts.
use super::{Foil, ItemQuad, ItemRenderer, ItemSink, SpecialHost, argb};
use crate::{block_entity_render::ModelPart, hud::Rect, mobs::EntityModelDocument};
use glam::{Mat4, Quat, Vec3};
use horizon_assets::item_model::{FoilType, SpecialKind, SpecialModel, StackView};
use serde_json::{Value, json};
use std::{collections::HashMap, f32::consts::PI, path::Path};

/// Entity model layers the special renderers bake (`ModelLayers`).
const LAYERS: [(&str, &str); 21] = [
    ("chest", "minecraft:chest#main"),
    ("double_chest_left", "minecraft:double_chest_left#main"),
    ("double_chest_right", "minecraft:double_chest_right#main"),
    ("shulker_box", "minecraft:shulker_box#main"),
    // 1.21.3 has one banner layer (`ModelLayers.BANNER`): flag, pole and bar
    // are children of the single `minecraft:banner#main` model. The
    // standing/wall x body/flag split is 1.21.4-only, so those four keys do
    // not exist in 1.21.3 data.
    ("banner", "minecraft:banner#main"),
    ("skeleton", "minecraft:skeleton_skull#main"),
    ("wither_skeleton", "minecraft:wither_skeleton_skull#main"),
    ("zombie", "minecraft:zombie_head#main"),
    ("creeper", "minecraft:creeper_head#main"),
    ("dragon", "minecraft:dragon_skull#main"),
    ("piglin", "minecraft:piglin_head#main"),
    ("player", "minecraft:player_head#main"),
    ("bell", "minecraft:bell#main"),
    ("book", "minecraft:book#main"),
    ("conduit_shell", "minecraft:conduit#shell"),
    ("decorated_pot_base", "minecraft:decorated_pot_base#main"),
    ("decorated_pot_sides", "minecraft:decorated_pot_sides#main"),
    ("shield", "minecraft:shield#main"),
    ("trident", "minecraft:trident#main"),
    // 1.21.3 renders a bed item as its two `BedRenderer` pieces
    // (`ModelLayers.BED_HEAD` / `BED_FOOT`).
    ("bed_head", "minecraft:bed_head#main"),
    ("bed_foot", "minecraft:bed_foot#main"),
];
const COPPER_GOLEM_LAYERS: [(&str, &str); 4] = [
    ("copper_golem", "minecraft:copper_golem#main"),
    (
        "copper_golem_running",
        "minecraft:copper_golem_running#main",
    ),
    (
        "copper_golem_sitting",
        "minecraft:copper_golem_sitting#main",
    ),
    ("copper_golem_star", "minecraft:copper_golem_star#main"),
];

pub(super) fn load_parts(root: &Path) -> HashMap<String, ModelPart> {
    let Ok(all) = std::fs::read(root.join("entity-models.json"))
        .map_err(|_| ())
        .and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|_| ()))
    else {
        return HashMap::new();
    };
    load_parts_from_value(&all)
}

pub(super) fn load_parts_from_document(
    document: &EntityModelDocument,
) -> HashMap<String, ModelPart> {
    load_parts_from_value(document.value())
}

fn load_parts_from_value(all: &Value) -> HashMap<String, ModelPart> {
    LAYERS
        .iter()
        .chain(COPPER_GOLEM_LAYERS.iter())
        .filter_map(|(key, layer)| {
            all.get(*layer)
                .map(|v| ((*key).to_owned(), ModelPart::parse(v)))
        })
        .collect()
}

/// Marks every quad passed on as drawn with a back-face-culling render type (`entitySolid`).
struct CullBack<'a>(&'a mut dyn ItemSink);
impl ItemSink for CullBack<'_> {
    fn quad(&mut self, quad: ItemQuad) {
        self.0.quad(ItemQuad {
            cull_back: true,
            ..quad
        });
    }
}

/// Marks every quad passed on as drawn with a render type that has an `OitPipelineSet`
/// (`RenderTypes.entityTranslucent`).
struct OitEntity<'a>(&'a mut dyn ItemSink);
impl ItemSink for OitEntity<'_> {
    fn quad(&mut self, quad: ItemQuad) {
        self.0.quad(ItemQuad { oit: true, ..quad });
    }
}

/// A pose override for a named part (`setupAnim`).
type Adjust<'a> = &'a dyn Fn(&str, &mut [f32; 9]);
fn none(_: &str, _: &mut [f32; 9]) {}

/// `ModelPart.translateAndRotate`.
fn part_matrix(parent: Mat4, p: &[f32; 9]) -> Mat4 {
    parent
        * Mat4::from_translation(Vec3::new(p[0], p[1], p[2]) / 16.0)
        * Mat4::from_quat(Quat::from_euler(glam::EulerRot::ZYX, p[5], p[4], p[3]))
        * Mat4::from_scale(Vec3::new(p[6], p[7], p[8]))
}
/// `ModelPart.render` of `part` (named `name`) as item quads.
#[allow(clippy::too_many_arguments)]
fn draw(
    part: &ModelPart,
    name: &str,
    parent: Mat4,
    adjust: Adjust,
    sprite: Rect,
    color: u32,
    foil: Foil,
    sink: &mut dyn ItemSink,
) {
    let mut p = part.pose;
    adjust(name, &mut p);
    let m = part_matrix(parent, &p);
    for poly in &part.polygons {
        let pos = poly.map(|v| m.transform_point3(Vec3::new(v[0], v[1], v[2]) / 16.0));
        let normal = (pos[1] - pos[0]).cross(pos[2] - pos[0]).normalize_or_zero();
        let normal = if normal == Vec3::ZERO {
            (pos[2] - pos[1])
                .cross(pos[3] - pos[1])
                .normalize_or(Vec3::Y)
        } else {
            normal
        };
        // A reflection reverses winding, not PoseStack normal directions.
        let normal = if m.determinant() < 0.0 {
            -normal
        } else {
            normal
        };
        sink.quad(ItemQuad {
            pos,
            uv: poly.map(|v| {
                [
                    sprite.u0 + (sprite.u1 - sprite.u0) * v[3],
                    sprite.v0 + (sprite.v1 - sprite.v0) * v[4],
                ]
            }),
            foil_uv: poly.map(|v| [v[3], v[4]]),
            gui_glint_uv: None,
            normal,
            color,
            foil,
            light_emission: 0,
            cull_back: false,
            translucent: false,
            oit: false,
        });
    }
    for (child_name, child) in &part.children {
        draw(child, child_name, m, adjust, sprite, color, foil, sink);
    }
}
/// `ModelPart.getExtentsForGui` from an identity pose.
fn extents_of(part: &ModelPart, name: &str, parent: Mat4, adjust: Adjust, out: &mut Vec<Vec3>) {
    if part.polygons.is_empty() && part.children.is_empty() {
        return;
    }
    let mut p = part.pose;
    adjust(name, &mut p);
    let m = part_matrix(parent, &p);
    for poly in &part.polygons {
        for v in poly {
            let q = m.transform_point3(Vec3::new(v[0], v[1], v[2]) / 16.0);
            if !out.contains(&q) {
                out.push(q);
            }
        }
    }
    for (child_name, child) in &part.children {
        extents_of(child, child_name, m, adjust, out);
    }
}
fn child<'a>(part: &'a ModelPart, name: &str) -> Option<&'a ModelPart> {
    part.child(name)
}

/// A texture identifier relative to `textures/` (`minecraft:entity/x` or a
/// full `minecraft:textures/entity/x.png`) as its atlas sprite name.
fn texture_sprite(id: &str) -> String {
    let path = id.strip_prefix("minecraft:").unwrap_or(id);
    let path = path.strip_prefix("textures/").unwrap_or(path);
    path.strip_suffix(".png").unwrap_or(path).to_owned()
}
fn mapped(directory: &str, id: &str) -> String {
    format!(
        "entity/{directory}/{}",
        id.strip_prefix("minecraft:").unwrap_or(id)
    )
}
/// `DyeColor.getTextureDiffuseColor` as ARGB.
fn dye(name: &str) -> u32 {
    0xFF00_0000 | crate::banner::dye_rgb(name)
}

/// The chest model of a chest type, with `ChestModel.setupAnim(openness)`.
fn chest_model(chest_type: &str) -> &'static str {
    match chest_type {
        "left" => "double_chest_left",
        "right" => "double_chest_right",
        _ => "chest",
    }
}
fn skull_layer(kind: &str) -> &'static str {
    match kind {
        "skeleton" => "skeleton",
        "wither_skeleton" => "wither_skeleton",
        "zombie" => "zombie",
        "creeper" => "creeper",
        "dragon" => "dragon",
        "piglin" => "piglin",
        _ => "player",
    }
}
/// `SkullBlockRenderer.SKIN_BY_TYPE`.
fn skull_texture(kind: &str) -> &'static str {
    match kind {
        "skeleton" => "entity/skeleton/skeleton",
        "wither_skeleton" => "entity/skeleton/wither_skeleton",
        "zombie" => "entity/zombie/zombie",
        "creeper" => "entity/creeper/creeper",
        "dragon" => "entity/enderdragon/dragon",
        "piglin" => "entity/piglin/piglin",
        _ => "entity/player/wide/steve",
    }
}
/// `SkullModelBase.setupAnim` for a head at `animation` (yRot = xRot = 0).
fn skull_pose(kind: &str, animation: f32) -> impl Fn(&str, &mut [f32; 9]) + '_ {
    move |name: &str, p: &mut [f32; 9]| match (kind, name) {
        (_, "head") => {
            p[3] = 0.0;
            p[4] = 0.0;
        }
        ("dragon", "jaw") => p[3] = (((animation * PI * 0.2) as f64).sin() as f32 + 1.0) * 0.2,
        ("piglin", "left_ear") => {
            p[5] = -((((animation * PI * 0.2 * 1.2) as f64).cos() + 2.5) as f32) * 0.2;
        }
        ("piglin", "right_ear") => {
            p[5] = ((((animation * PI * 0.2) as f64).cos() + 2.5) as f32) * 0.2;
        }
        _ => {}
    }
}
fn shulker_pose(progress: f32) -> impl Fn(&str, &mut [f32; 9]) {
    move |name: &str, p: &mut [f32; 9]| {
        if name == "lid" {
            p[0] = 0.0;
            p[1] = 24.0 - progress * 0.5 * 16.0;
            p[2] = 0.0;
            p[4] = 270.0 * progress * (PI / 180.0);
        }
    }
}
fn chest_pose(open: f32) -> impl Fn(&str, &mut [f32; 9]) {
    move |name: &str, p: &mut [f32; 9]| {
        if name == "lid" || name == "lock" {
            p[3] = -(open * (PI / 2.0));
        }
    }
}
/// The banner flag's wave at time 0 (`BannerRenderer.render`'s
/// `(-0.0125 + 0.01 * cos(2 * PI * t)) * PI`; `BannerFlagModel.setupAnim`
/// in 1.21.4).
fn flag_pose(name: &str, p: &mut [f32; 9]) {
    if name == "flag" {
        p[3] = (-0.0125 + 0.01 * (2.0 * PI * 0.0f32).cos()) * PI;
    }
}
/// `BookModel.setupAnim`.
fn book_pose(openness: f32, flip1: f32, flip2: f32) -> impl Fn(&str, &mut [f32; 9]) {
    move |name: &str, p: &mut [f32; 9]| match name {
        "left_lid" => p[4] = PI + openness,
        "right_lid" => p[4] = -openness,
        "left_pages" => {
            p[4] = openness;
            p[0] = openness.sin();
        }
        "right_pages" => {
            p[4] = -openness;
            p[0] = openness.sin();
        }
        "flip_page1" => {
            p[4] = openness - openness * 2.0 * flip1;
            p[0] = openness.sin();
        }
        "flip_page2" => {
            p[4] = openness - openness * 2.0 * flip2;
            p[0] = openness.sin();
        }
        _ => {}
    }
}
/// `CopperGolemStatueModel.setupAnim`.
fn statue_pose(name: &str, p: &mut [f32; 9]) {
    if name == "root" {
        p[1] = 0.0;
        p[5] = PI;
    }
}
fn statue_layer(pose: &str) -> &'static str {
    match pose {
        "running" => "copper_golem_running",
        "sitting" => "copper_golem_sitting",
        "star" => "copper_golem_star",
        _ => "copper_golem",
    }
}
/// `BedRenderer.renderPiece`'s pose for one piece of the item form (the
/// fake block entity has no level, so the direction is SOUTH): up 0.5625,
/// the foot a block further back, then `Axis.XP` 90°. The `ZP` 180° plus
/// SOUTH's 180° cancel, and the two half-block translations cancel with
/// them, so only the lift and the X rotation remain.
fn bed_piece_pose(pose: Mat4, foot: bool) -> Mat4 {
    pose * Mat4::from_translation(Vec3::new(0.0, 0.5625, if foot { -1.0 } else { 0.0 }))
        * Mat4::from_rotation_x(PI / 2.0)
}

/// `SpecialModelRenderer.getExtents`.
pub(super) fn extents(renderer: &ItemRenderer, model: &SpecialModel) -> Vec<Vec3> {
    let mut out = Vec::new();
    let id = Mat4::IDENTITY;
    let mut add = |key: &str, adjust: Adjust| {
        if let Some(part) = renderer.part(key) {
            extents_of(part, "root", id, adjust, &mut out);
        }
    };
    match &model.kind {
        SpecialKind::Bell => add("bell", &none),
        SpecialKind::Banner { .. } => {
            // The single 1.21.3 banner layer, flag posed by the wave.
            add("banner", &flag_pose);
        }
        SpecialKind::Book {
            open_angle,
            page1,
            page2,
        } => add(
            "book",
            &book_pose(open_angle * (PI / 180.0), *page1, *page2),
        ),
        SpecialKind::Conduit => add("conduit_shell", &none),
        SpecialKind::Bed { .. } => {
            // The head and foot pieces, posed as `BedRenderer` poses them.
            for (key, foot) in [("bed_head", false), ("bed_foot", true)] {
                if let Some(part) = renderer.part(key) {
                    extents_of(part, "root", bed_piece_pose(id, foot), &none, &mut out);
                }
            }
        }
        SpecialKind::Chest {
            openness,
            chest_type,
            ..
        } => add(chest_model(chest_type), &chest_pose(*openness)),
        SpecialKind::CopperGolemStatue { pose, .. } => add(statue_layer(pose), &statue_pose),
        SpecialKind::DecoratedPot => {
            if let Some(base) = renderer.part("decorated_pot_base") {
                // `neck`, `top` and `bottom` are posed from an identity stack.
                for name in ["neck", "top", "bottom"] {
                    if let Some(part) = child(base, name) {
                        extents_of(part, name, id, &none, &mut out);
                    }
                }
            }
        }
        SpecialKind::EndCube { .. } => {}
        SpecialKind::Head {
            kind, animation, ..
        } => add(skull_layer(kind), &skull_pose(kind, *animation)),
        SpecialKind::PlayerHead => add("player", &none),
        SpecialKind::ShulkerBox { openness, .. } => add("shulker_box", &shulker_pose(*openness)),
        SpecialKind::Shield => add("shield", &none),
        SpecialKind::Trident => add("trident", &none),
    }
    out
}

/// Banner pattern layers of a `minecraft:banner_patterns` value: the
/// pattern identifier (or inline asset) and the dye.
fn pattern_layers(v: &Value) -> Vec<(String, String)> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|layer| {
            let pattern = match &layer["pattern"] {
                Value::String(s) => s.clone(),
                Value::Object(o) => format!("#asset:{}", o.get("asset_id")?.as_str()?),
                _ => return None,
            };
            let color = layer["color"].as_str()?.to_owned();
            Some((pattern, color))
        })
        .collect()
}
fn pattern_texture(host: &dyn SpecialHost, banner: bool, pattern: &str) -> Option<String> {
    if let Some(asset) = pattern.strip_prefix("#asset:") {
        let path = asset.strip_prefix("minecraft:").unwrap_or(asset);
        return Some(format!(
            "entity/{}/{path}",
            if banner { "banner" } else { "shield" }
        ));
    }
    if banner {
        host.banner_texture(pattern)
    } else {
        host.shield_texture(pattern)
    }
}
/// `DecoratedPotPatterns.getPatternFromItem` for one side's sherd item.
fn pot_side(item: Option<&str>) -> String {
    let item = item.map(|i| i.strip_prefix("minecraft:").unwrap_or(i));
    match item.and_then(|i| i.strip_suffix("_pottery_sherd")) {
        Some(name) => format!("entity/decorated_pot/{name}_pottery_pattern"),
        None => "entity/decorated_pot/decorated_pot_side".to_owned(),
    }
}
/// `PotDecorations` as [back, left, right, front] item ids, from the list
/// codec or a keyed object.
fn pot_sides(v: &Value) -> [Option<String>; 4] {
    let id = |s: &Value| match s {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) => o.get("id").and_then(Value::as_str).map(str::to_owned),
        _ => None,
    };
    match v {
        Value::Array(a) => std::array::from_fn(|i| a.get(i).and_then(id)),
        Value::Object(o) => ["back", "left", "right", "front"].map(|k| o.get(k).and_then(id)),
        _ => Default::default(),
    }
}

/// `LoomScreen`'s result preview: the flag child of the single 1.21.3
/// banner layer (`ModelLayers.BANNER`, held flat with `xRot` 0 and `y` -32
/// from the baked pose) in the banner base texture, then
/// `BannerRenderer.renderPatterns` (the base colour and up to 16 layers of
/// `(texture, dye)`).
pub(super) fn submit_banner_result(
    renderer: &ItemRenderer,
    pose: Mat4,
    base: &str,
    layers: &[(String, String)],
    sprites: &HashMap<String, Rect>,
    sink: &mut dyn ItemSink,
) {
    let Some(flag) = renderer.part("banner").and_then(|b| child(b, "flag")) else {
        return;
    };
    let mut part = |texture: &str, color: u32| {
        if let Some(r) = sprites.get(texture).copied() {
            // The loom holds the flag flat: `LoomScreen` sets `xRot` 0,
            // not the wave pose.
            draw(flag, "flag", pose, &none, r, color, Foil::None, sink);
        }
    };
    part("entity/banner/banner_base", argb(-1));
    part("entity/banner/base", dye(base));
    for (texture, color) in layers.iter().take(16) {
        part(texture, dye(color));
    }
}

/// `GuiBookModelRenderer.renderToTexture`'s book under `pose`: `BookModel`
/// set up for `BookModel.State.forAnimation(0, page1, page2, open)`.
pub(super) fn submit_book(
    renderer: &ItemRenderer,
    pose: Mat4,
    open: f32,
    page1: f32,
    page2: f32,
    sprites: &HashMap<String, Rect>,
    sink: &mut dyn ItemSink,
) {
    let (Some(book), Some(r)) = (
        renderer.part("book"),
        sprites
            .get("entity/enchantment/enchanting_table_book")
            .copied(),
    ) else {
        return;
    };
    // forAnimation at time 0: (sin(0) * 0.1 + 1.25) * open.
    let pose_for = book_pose(1.25 * open, page1, page2);
    draw(book, "root", pose, &pose_for, r, argb(-1), Foil::None, sink);
}

/// `SpecialModelRenderer.submit`.
#[allow(clippy::too_many_arguments)]
pub(super) fn submit(
    renderer: &ItemRenderer,
    model: &SpecialModel,
    argument: &Value,
    has_foil: bool,
    pose: Mat4,
    sprites: &HashMap<String, Rect>,
    host: &dyn SpecialHost,
    sink: &mut dyn ItemSink,
) {
    let white = argb(-1);
    let mut part = |key: &str, adjust: Adjust, texture: &str, color: u32, foil: Foil| {
        if let (Some(p), Some(r)) = (renderer.part(key), sprites.get(texture).copied()) {
            draw(p, "root", pose, adjust, r, color, foil, sink);
        }
    };
    match &model.kind {
        SpecialKind::Bell => part("bell", &none, "entity/bell/bell_body", white, Foil::None),
        SpecialKind::Book {
            open_angle,
            page1,
            page2,
        } => part(
            "book",
            &book_pose(open_angle * (PI / 180.0), *page1, *page2),
            "entity/enchantment/enchanting_table_book",
            white,
            Foil::None,
        ),
        SpecialKind::Conduit => {
            part(
                "conduit_shell",
                &none,
                "entity/conduit/base",
                white,
                Foil::None,
            );
        }
        SpecialKind::Chest {
            texture,
            openness,
            chest_type,
        } => part(
            chest_model(chest_type),
            &chest_pose(*openness),
            &mapped("chest", texture),
            white,
            Foil::None,
        ),
        SpecialKind::ShulkerBox { texture, openness } => part(
            "shulker_box",
            &shulker_pose(*openness),
            &mapped("shulker", texture),
            white,
            Foil::None,
        ),
        SpecialKind::CopperGolemStatue { texture, pose: p } => part(
            statue_layer(p),
            &statue_pose,
            &texture_sprite(texture),
            white,
            Foil::None,
        ),
        SpecialKind::Head {
            kind,
            texture,
            animation,
        } => {
            let skin = texture
                .as_deref()
                .map(|t| format!("entity/{}", t.strip_prefix("minecraft:").unwrap_or(t)))
                .unwrap_or_else(|| skull_texture(kind).to_owned());
            part(
                skull_layer(kind),
                &skull_pose(kind, *animation),
                &skin,
                white,
                Foil::None,
            );
        }
        SpecialKind::PlayerHead => {
            let skin = (!argument.is_null())
                .then(|| host.player_skin(argument))
                .flatten()
                .unwrap_or_else(|| "entity/player/slim/steve".to_owned());
            // `PlayerHeadSpecialRenderer`: the skin's `entityTranslucent` render type.
            if let (Some(p), Some(r)) = (renderer.part("player"), sprites.get(&skin).copied()) {
                draw(
                    p,
                    "root",
                    pose,
                    &none,
                    r,
                    white,
                    Foil::None,
                    &mut OitEntity(sink),
                );
            }
        }
        SpecialKind::Trident => {
            let foil = if has_foil { Foil::Standard } else { Foil::None };
            part("trident", &none, "entity/trident/trident", white, foil);
        }
        SpecialKind::Banner { color, .. } => {
            // 1.21.3 has one banner layer and no wall-banner item model:
            // the fake block entity `renderByItem` builds is always a
            // standing banner, so `wall` draws the same standing form.
            // `BannerRenderer.render`: pole, bar and flag in the base
            // texture, the flag posed by the wave.
            part(
                "banner",
                &flag_pose,
                "entity/banner/banner_base",
                white,
                Foil::None,
            );
            // `renderPatterns`: the flag's base layer in the banner's
            // colour, then up to 16 pattern layers, all on the flag alone.
            if let Some(flag) = renderer.part("banner").and_then(|b| child(b, "flag")) {
                let mut layer = |texture: &str, color: u32| {
                    if let Some(r) = sprites.get(texture).copied() {
                        draw(flag, "flag", pose, &flag_pose, r, color, Foil::None, sink);
                    }
                };
                layer("entity/banner/base", dye(color));
                for (pattern, color) in pattern_layers(argument).into_iter().take(16) {
                    if let Some(t) = pattern_texture(host, true, &pattern) {
                        layer(&t, dye(&color));
                    }
                }
            }
        }
        SpecialKind::Bed { texture } => {
            // `BedRenderer.render` of the fake block entity (no level):
            // the head and foot pieces, SOUTH, in `Sheets.BED_TEXTURES`
            // (`entity/bed/<color>`), with the `entitySolid` render type.
            let sprite = texture_sprite(texture);
            let sink = &mut CullBack(sink);
            for (key, foot) in [("bed_head", false), ("bed_foot", true)] {
                if let (Some(p), Some(r)) = (renderer.part(key), sprites.get(&sprite).copied()) {
                    draw(
                        p,
                        "root",
                        bed_piece_pose(pose, foot),
                        &none,
                        r,
                        white,
                        Foil::None,
                        sink,
                    );
                }
            }
        }
        SpecialKind::Shield => {
            let patterns = pattern_layers(&argument["minecraft:banner_patterns"]);
            let base_color = argument["minecraft:base_color"].as_str();
            let has_patterns = !patterns.is_empty() || base_color.is_some();
            let base = if has_patterns {
                "entity/shield/shield_base"
            } else {
                "entity/shield/shield_base_nopattern"
            };
            // Without patterns: `entitySolidGlint`. With them, vanilla draws
            // `patternedShieldGlint` last, the glint alone over the finished
            // plate. A foil quad here is its texture with the glint over it
            // (the GUI adds the glint masked by the layer's alpha, the world
            // shader composites it), so every layer carries the foil: each
            // pixel ends with the glint once, over the layers below it.
            // Redrawing the base with the foil would cover the patterns.
            let foil = if has_foil { Foil::Standard } else { Foil::None };
            part("shield", &none, base, white, foil);
            if has_patterns {
                part(
                    "shield",
                    &none,
                    "entity/shield/base",
                    dye(base_color.unwrap_or("white")),
                    foil,
                );
                for (pattern, color) in patterns.into_iter().take(16) {
                    if let Some(t) = pattern_texture(host, false, &pattern) {
                        part("shield", &none, &t, dye(&color), foil);
                    }
                }
            }
        }
        SpecialKind::DecoratedPot => {
            let sides = pot_sides(argument);
            // `DecoratedPotRenderer` draws every part with `entitySolid`.
            let sink = &mut CullBack(sink);
            if let Some(base) = renderer.part("decorated_pot_base")
                && let Some(r) = sprites
                    .get("entity/decorated_pot/decorated_pot_base")
                    .copied()
            {
                for name in ["neck", "top", "bottom"] {
                    if let Some(p) = child(base, name) {
                        draw(p, name, pose, &none, r, white, Foil::None, sink);
                    }
                }
            }
            if let Some(side_parts) = renderer.part("decorated_pot_sides") {
                for (i, name) in ["back", "left", "right", "front"].into_iter().enumerate() {
                    let texture = pot_side(sides[i].as_deref());
                    if let (Some(p), Some(r)) = (child(side_parts, name), sprites.get(&texture)) {
                        draw(p, name, pose, &none, *r, white, Foil::None, sink);
                    }
                }
            }
        }
        // `EndCubeSpecialRenderer` draws the end portal/gateway effect; no
        // bundled item uses it.
        SpecialKind::EndCube { .. } => {}
    }
}

/// `ItemRenderer.renderItem`'s gate onto `BlockEntityWithoutLevelRenderer`:
/// a model whose baked form `isCustomRenderer` (a `builtin/entity` model)
/// renders through `renderByItem`, not as quads — and an unfoiled trident
/// does too, even though its model is flat (`item/generated`). Returns the
/// special model the stack draws as, or `None` when it draws quads.
/// `custom_renderer` is the baked model's `BakedItemModel.custom_renderer`.
pub(super) fn bewlr_special(
    stack: &StackView,
    foil: FoilType,
    custom_renderer: bool,
) -> Option<SpecialModel> {
    if custom_renderer {
        return dispatch(stack);
    }
    if stack.item == "minecraft:trident" && foil == FoilType::None {
        return Some(SpecialModel {
            kind: SpecialKind::Trident,
        });
    }
    None
}

/// `BlockEntityWithoutLevelRenderer.renderByItem`'s dispatch on the stack:
/// skulls, banners, beds, shulker boxes, conduit, chests, decorated pots,
/// shields and tridents. A bell or spyglass is not one: their item models
/// are flat (`item/generated`) and `renderByItem` has no branch for them.
fn dispatch(stack: &StackView) -> Option<SpecialModel> {
    let item = stack.item.strip_prefix("minecraft:")?;
    let kind = match item {
        "shield" => SpecialKind::Shield,
        "chest" => SpecialKind::Chest {
            texture: "minecraft:normal".to_owned(),
            openness: 0.0,
            chest_type: "single".to_owned(),
        },
        "trapped_chest" => SpecialKind::Chest {
            texture: "minecraft:trapped".to_owned(),
            openness: 0.0,
            chest_type: "single".to_owned(),
        },
        "ender_chest" => SpecialKind::Chest {
            texture: "minecraft:ender".to_owned(),
            openness: 0.0,
            chest_type: "single".to_owned(),
        },
        "conduit" => SpecialKind::Conduit,
        "decorated_pot" => SpecialKind::DecoratedPot,
        "trident" => SpecialKind::Trident,
        "skeleton_skull" => SpecialKind::Head {
            kind: "skeleton".to_owned(),
            texture: None,
            animation: 0.0,
        },
        "wither_skeleton_skull" => SpecialKind::Head {
            kind: "wither_skeleton".to_owned(),
            texture: None,
            animation: 0.0,
        },
        "zombie_head" => SpecialKind::Head {
            kind: "zombie".to_owned(),
            texture: None,
            animation: 0.0,
        },
        "creeper_head" => SpecialKind::Head {
            kind: "creeper".to_owned(),
            texture: None,
            animation: 0.0,
        },
        "dragon_head" => SpecialKind::Head {
            kind: "dragon".to_owned(),
            texture: None,
            animation: 0.0,
        },
        "piglin_head" => SpecialKind::Head {
            kind: "piglin".to_owned(),
            texture: None,
            animation: 0.0,
        },
        "player_head" => SpecialKind::PlayerHead,
        _ => return dispatch_suffix(item),
    };
    Some(SpecialModel { kind })
}

/// The dyed suffixes: a banner, bed or shulker box by its colour. The codec
/// decode validates the dye, so a non-dye suffix (a mod's `foo_banner`)
/// draws quads instead of a banner.
fn dispatch_suffix(item: &str) -> Option<SpecialModel> {
    if let Some(color) = item.strip_suffix("_banner") {
        return SpecialModel::decode(&json!({
            "type": "minecraft:banner",
            "color": color,
        }))
        .ok();
    }
    if let Some(color) = item.strip_suffix("_bed") {
        return SpecialModel::decode(&json!({
            "type": "minecraft:bed",
            "texture": format!("minecraft:entity/bed/{color}"),
        }))
        .ok();
    }
    if let Some(color) = item.strip_suffix("_shulker_box") {
        return SpecialModel::decode(&json!({
            "type": "minecraft:shulker_box",
            "texture": format!("minecraft:shulker_{color}"),
        }))
        .ok();
    }
    if item == "shulker_box" {
        return SpecialModel::decode(&json!({
            "type": "minecraft:shulker_box",
            "texture": "minecraft:shulker",
        }))
        .ok();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pot_sides_read_both_shapes() {
        let list = serde_json::json!(["minecraft:brick", "minecraft:angler_pottery_sherd"]);
        let sides = pot_sides(&list);
        assert_eq!(
            pot_side(sides[0].as_deref()),
            "entity/decorated_pot/decorated_pot_side"
        );
        assert_eq!(
            pot_side(sides[1].as_deref()),
            "entity/decorated_pot/angler_pottery_pattern"
        );
        assert_eq!(
            pot_side(sides[3].as_deref()),
            "entity/decorated_pot/decorated_pot_side"
        );
    }
    #[test]
    fn texture_ids_map_to_sprites() {
        assert_eq!(
            texture_sprite("minecraft:textures/entity/copper_golem/copper_golem.png"),
            "entity/copper_golem/copper_golem"
        );
        assert_eq!(
            mapped("chest", "minecraft:christmas"),
            "entity/chest/christmas"
        );
    }

    #[test]
    fn model_normals_follow_the_pose_not_the_mirrored_winding() {
        let part = ModelPart::parse(&serde_json::json!({
            "pose": [0, 0, 0, 0, 0, 0, 1, 1, 1],
            "polygons": [[[0, 0, 0, 0, 0], [1, 0, -1, 1, 0],
                          [0, 1, -1, 1, 1], [-1, 1, 0, 0, 1]]],
            "children": {}
        }));
        let sprite = Rect {
            u0: 0.0,
            v0: 0.0,
            u1: 1.0,
            v1: 1.0,
            w: 16,
            h: 16,
        };
        let local = Vec3::ONE.normalize();
        for scale in [
            Vec3::ONE,
            Vec3::new(16.0, -16.0, 16.0),
            Vec3::new(2.0, 3.0, -4.0),
            Vec3::new(-2.0, -3.0, 4.0),
        ] {
            let pose = Mat4::from_rotation_y(0.7) * Mat4::from_scale(scale);
            let mut quads = Vec::new();
            draw(
                &part,
                "root",
                pose,
                &none,
                sprite,
                argb(-1),
                Foil::None,
                &mut quads,
            );
            assert_eq!(quads.len(), 1);
            let expected = super::super::transform_normal(pose, local);
            assert!(
                (quads[0].normal - expected).length() < 1e-6,
                "scale {scale:?}: {:?} != {expected:?}",
                quads[0].normal
            );
        }
    }
    /// `ShieldSpecialRenderer.submit` of an enchanted shield with a banner:
    /// the glint goes over the patterns, and nothing covers them after.
    #[test]
    fn an_enchanted_banner_shield_keeps_its_patterns_under_the_glint() {
        let root =
            std::env::temp_dir().join(format!("horizon-shield-glint-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("items.json"), "{}").unwrap();
        std::fs::write(
            root.join("entity-models.json"),
            serde_json::json!({"minecraft:shield#main": {
                "pose": [0, 0, 0, 0, 0, 0, 1, 1, 1],
                "polygons": [[[0, 0, 0, 0, 0], [1, 0, 0, 1, 0],
                              [1, 1, 0, 1, 1], [0, 1, 0, 0, 1]]],
                "children": {}
            }})
            .to_string(),
        )
        .unwrap();
        let library = crate::model_library::ParsedModels::default().into_item_library();
        let renderer = ItemRenderer::load_with_library(&root, library).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        let textures = [
            "entity/shield/shield_base",
            "entity/shield/shield_base_nopattern",
            "entity/shield/base",
            "entity/shield/stripe_bottom",
        ];
        // A sprite per texture, told apart by its u0.
        let sprites: HashMap<String, Rect> = textures
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let u0 = i as f32 / 8.0;
                let rect = Rect {
                    u0,
                    v0: 0.0,
                    u1: u0 + 0.1,
                    v1: 0.1,
                    w: 16,
                    h: 16,
                };
                ((*t).to_owned(), rect)
            })
            .collect();
        let drawn = |argument: Value, has_foil: bool| {
            let mut quads: Vec<ItemQuad> = Vec::new();
            submit(
                &renderer,
                &SpecialModel {
                    kind: SpecialKind::Shield,
                },
                &argument,
                has_foil,
                Mat4::IDENTITY,
                &sprites,
                &super::super::NoHost,
                &mut quads,
            );
            quads
                .iter()
                .map(|q| {
                    let texture = textures
                        .iter()
                        .find(|t| sprites[**t].u0 == q.uv[0][0].min(q.uv[1][0]))
                        .unwrap();
                    (*texture, q.foil)
                })
                .collect::<Vec<_>>()
        };
        let banner = serde_json::json!({
            "minecraft:base_color": "red",
            "minecraft:banner_patterns": [{
                "pattern": {"asset_id": "minecraft:stripe_bottom",
                            "translation_key": "block.minecraft.banner.stripe_bottom"},
                "color": "blue"
            }]
        });
        assert_eq!(
            drawn(banner.clone(), true),
            [
                ("entity/shield/shield_base", Foil::Standard),
                ("entity/shield/base", Foil::Standard),
                ("entity/shield/stripe_bottom", Foil::Standard),
            ]
        );
        assert_eq!(
            drawn(banner, false),
            [
                ("entity/shield/shield_base", Foil::None),
                ("entity/shield/base", Foil::None),
                ("entity/shield/stripe_bottom", Foil::None),
            ]
        );
        assert_eq!(
            drawn(Value::Null, true),
            [("entity/shield/shield_base_nopattern", Foil::Standard)]
        );
    }
    /// A banner item draws from the single 1.21.3 banner layer: 1.21.3 has
    /// one `ModelLayers.BANNER` (flag, pole and bar as children of
    /// `minecraft:banner#main`); the 1.21.4 standing/wall x body/flag split
    /// does not exist here, so a renderer built from 1.21.3 data holds no
    /// `standing_banner` key at all.
    #[test]
    fn a_banner_item_draws_from_the_single_1_21_3_banner_layer() {
        let root =
            std::env::temp_dir().join(format!("horizon-banner-layer-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("items.json"), "{}").unwrap();
        let child = |y: f32| {
            serde_json::json!({
                "pose": [0, y, 0, 0, 0, 0, 1, 1, 1],
                "polygons": [[[0, 0, 0, 0, 0], [1, 0, 0, 1, 0],
                              [1, 1, 0, 1, 1], [0, 1, 0, 0, 1]]],
                "children": {}
            })
        };
        std::fs::write(
            root.join("entity-models.json"),
            serde_json::json!({"minecraft:banner#main": {
                "pose": [0, 0, 0, 0, 0, 0, 1, 1, 1],
                "polygons": [],
                "children": {
                    "pole": child(0.0),
                    "bar": child(0.0),
                    "flag": child(-32.0)
                }
            }})
            .to_string(),
        )
        .unwrap();
        let library = crate::model_library::ParsedModels::default().into_item_library();
        let renderer = ItemRenderer::load_with_library(&root, library).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        let textures = [
            "entity/banner/banner_base",
            "entity/banner/base",
            "entity/banner/stripe_bottom",
        ];
        let sprites: HashMap<String, Rect> = textures
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let u0 = i as f32 / 8.0;
                let rect = Rect {
                    u0,
                    v0: 0.0,
                    u1: u0 + 0.1,
                    v1: 0.1,
                    w: 16,
                    h: 16,
                };
                ((*t).to_owned(), rect)
            })
            .collect();
        let texture_of = |quads: &[ItemQuad]| {
            let mut found: Vec<&str> = quads
                .iter()
                .map(|q| {
                    *textures
                        .iter()
                        .find(|t| sprites[**t].u0 == q.uv[0][0].min(q.uv[1][0]))
                        .unwrap()
                })
                .collect();
            found.sort_unstable();
            found
        };
        let argument = serde_json::json!([{
            "pattern": {"asset_id": "minecraft:stripe_bottom",
                        "translation_key": "block.minecraft.banner.stripe_bottom"},
            "color": "blue"
        }]);
        for wall in [false, true] {
            let mut quads: Vec<ItemQuad> = Vec::new();
            submit(
                &renderer,
                &SpecialModel {
                    kind: SpecialKind::Banner {
                        color: "red".to_owned(),
                        wall,
                    },
                },
                &argument,
                false,
                Mat4::IDENTITY,
                &sprites,
                &super::super::NoHost,
                &mut quads,
            );
            // Pole, bar and flag in the base texture, the flag's base colour
            // and the one pattern layer, all on the flag alone: the wall
            // form draws the same standing banner.
            assert_eq!(
                texture_of(&quads),
                [
                    "entity/banner/banner_base",
                    "entity/banner/banner_base",
                    "entity/banner/banner_base",
                    "entity/banner/base",
                    "entity/banner/stripe_bottom",
                ]
            );
        }
        // The loom's result preview draws the flag alone, held flat:
        // `LoomScreen` sets `xRot` 0, so the flag keeps its baked pose.
        let mut quads: Vec<ItemQuad> = Vec::new();
        submit_banner_result(
            &renderer,
            Mat4::IDENTITY,
            "red",
            &[("entity/banner/stripe_bottom".to_owned(), "blue".to_owned())],
            &sprites,
            &mut quads,
        );
        assert_eq!(
            texture_of(&quads),
            [
                "entity/banner/banner_base",
                "entity/banner/base",
                "entity/banner/stripe_bottom",
            ]
        );
        assert!(
            quads[0].pos[2][2].abs() < 1e-6,
            "the loom flag is flat, not wave-posed: {:?}",
            quads[0].pos[2]
        );
    }
    /// `DecoratedPotRenderer` draws every part with `RenderTypes.entitySolid`,
    /// whose pipeline culls back faces: the pot's flat `top` and `bottom`
    /// planes would otherwise show both sides and z-fight in the hand too.
    #[test]
    fn the_decorated_pot_item_culls_its_back_faces() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/horizon-client")
            .join(horizon_core::VANILLA_VERSION);
        if !root.join("entity-models.json").exists() {
            return;
        }
        let renderer = ItemRenderer::load(&root).unwrap();
        let sprite = Rect {
            u0: 0.25,
            v0: 0.125,
            u1: 0.375,
            v1: 0.25,
            w: 16,
            h: 16,
        };
        let sprites: HashMap<String, Rect> = [
            "entity/decorated_pot/decorated_pot_base",
            "entity/decorated_pot/decorated_pot_side",
        ]
        .into_iter()
        .map(|name| (name.to_owned(), sprite))
        .collect();
        let model = SpecialModel {
            kind: SpecialKind::DecoratedPot,
        };
        let mut quads: Vec<ItemQuad> = Vec::new();
        submit(
            &renderer,
            &model,
            &Value::Null,
            false,
            Mat4::IDENTITY,
            &sprites,
            &super::super::NoHost,
            &mut quads,
        );
        assert!(!quads.is_empty(), "the pot item draws its parts");
        assert!(
            quads.iter().all(|q| q.cull_back),
            "entitySolid culls the pot's back faces"
        );
    }
    /// A bed item draws its two `BedRenderer` pieces — the head at the
    /// item's origin and the foot a block back, both posed by the X 90° —
    /// in `entity/bed/<color>` with the `entitySolid` back-face culling.
    #[test]
    fn a_bed_item_draws_its_head_and_foot_pieces() {
        let root = std::env::temp_dir().join(format!("horizon-bed-item-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("items.json"), "{}").unwrap();
        let piece = serde_json::json!({
            "pose": [0, 0, 0, 0, 0, 0, 1, 1, 1],
            "polygons": [[[0, 0, 0, 0, 0], [16, 0, 0, 1, 0],
                          [16, 16, 0, 1, 1], [0, 16, 0, 0, 1]]],
            "children": {}
        });
        std::fs::write(
            root.join("entity-models.json"),
            serde_json::json!({
                "minecraft:bed_head#main": piece,
                "minecraft:bed_foot#main": piece,
            })
            .to_string(),
        )
        .unwrap();
        let library = crate::model_library::ParsedModels::default().into_item_library();
        let renderer = ItemRenderer::load_with_library(&root, library).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        let sprite = Rect {
            u0: 0.0,
            v0: 0.0,
            u1: 1.0,
            v1: 1.0,
            w: 16,
            h: 16,
        };
        let sprites: HashMap<String, Rect> = [("entity/bed/red".to_owned(), sprite)]
            .into_iter()
            .collect();
        let model = SpecialModel {
            kind: SpecialKind::Bed {
                texture: "minecraft:entity/bed/red".to_owned(),
            },
        };
        let mut quads: Vec<ItemQuad> = Vec::new();
        submit(
            &renderer,
            &model,
            &Value::Null,
            false,
            Mat4::IDENTITY,
            &sprites,
            &super::super::NoHost,
            &mut quads,
        );
        // One quad per piece, head first: the head spans z 0..1, the foot
        // z -1..0, both lifted 0.5625.
        assert_eq!(quads.len(), 2);
        assert!(
            quads.iter().all(|q| q.cull_back),
            "entitySolid culls the bed's back faces"
        );
        let z_range = |q: &ItemQuad| {
            let mut zs: Vec<f32> = q.pos.iter().map(|p| p.z).collect();
            zs.sort_by(f32::total_cmp);
            (zs[0], zs[3])
        };
        assert_eq!(z_range(&quads[0]), (0.0, 1.0));
        assert_eq!(z_range(&quads[1]), (-1.0, 0.0));
        assert!(
            quads.iter().all(|q| (q.pos[0].y - 0.5625).abs() < 1e-6),
            "both pieces sit at 0.5625: {:?}",
            quads[0].pos[0]
        );
        // The extents cover both pieces.
        let points = extents(&renderer, &model);
        assert!(!points.is_empty());
        assert!(points.iter().any(|p| (p.z - 1.0).abs() < 1e-6));
        assert!(points.iter().any(|p| (p.z + 1.0).abs() < 1e-6));
    }
    /// `renderByItem`'s dispatch: every 1.21.3 item whose model is
    /// `builtin/entity` maps to its special model, an unfoiled trident
    /// maps even though its model is flat, and a bell, a spyglass or a
    /// plain item draws quads.
    #[test]
    fn the_without_level_dispatch_covers_its_items() {
        let special = |item: &str, foil: FoilType, custom: bool| {
            bewlr_special(&StackView::new(item, 1), foil, custom)
        };
        let kind = |item: &str| special(item, FoilType::None, true).map(|m| m.kind);
        assert_eq!(kind("minecraft:shield"), Some(SpecialKind::Shield));
        assert_eq!(
            kind("minecraft:chest"),
            Some(SpecialKind::Chest {
                texture: "minecraft:normal".to_owned(),
                openness: 0.0,
                chest_type: "single".to_owned(),
            })
        );
        assert_eq!(
            kind("minecraft:trapped_chest"),
            Some(SpecialKind::Chest {
                texture: "minecraft:trapped".to_owned(),
                openness: 0.0,
                chest_type: "single".to_owned(),
            })
        );
        assert_eq!(
            kind("minecraft:ender_chest"),
            Some(SpecialKind::Chest {
                texture: "minecraft:ender".to_owned(),
                openness: 0.0,
                chest_type: "single".to_owned(),
            })
        );
        assert_eq!(kind("minecraft:conduit"), Some(SpecialKind::Conduit));
        assert_eq!(
            kind("minecraft:decorated_pot"),
            Some(SpecialKind::DecoratedPot)
        );
        assert_eq!(
            kind("minecraft:red_bed"),
            Some(SpecialKind::Bed {
                texture: "minecraft:entity/bed/red".to_owned(),
            })
        );
        assert_eq!(
            kind("minecraft:white_banner"),
            Some(SpecialKind::Banner {
                color: "white".to_owned(),
                wall: false,
            })
        );
        assert_eq!(
            kind("minecraft:skeleton_skull"),
            Some(SpecialKind::Head {
                kind: "skeleton".to_owned(),
                texture: None,
                animation: 0.0,
            })
        );
        assert_eq!(kind("minecraft:player_head"), Some(SpecialKind::PlayerHead));
        assert_eq!(
            kind("minecraft:white_shulker_box"),
            Some(SpecialKind::ShulkerBox {
                texture: "minecraft:shulker_white".to_owned(),
                openness: 0.0,
            })
        );
        assert_eq!(
            kind("minecraft:shulker_box"),
            Some(SpecialKind::ShulkerBox {
                texture: "minecraft:shulker".to_owned(),
                openness: 0.0,
            })
        );
        assert_eq!(kind("minecraft:trident"), Some(SpecialKind::Trident));
        // A bell, a spyglass and a plain item draw quads, as does a
        // non-dye `_banner` suffix: `renderByItem` has no branch for them.
        for item in [
            "minecraft:bell",
            "minecraft:spyglass",
            "minecraft:diamond_sword",
            "minecraft:foo_banner",
        ] {
            assert_eq!(kind(item), None, "{item} draws quads");
        }
        // The trident's flat model still goes through the without-level
        // renderer while it has no foil; an enchanted one draws its flat
        // model with the glint instead.
        assert_eq!(
            special("minecraft:trident", FoilType::None, false).map(|m| m.kind),
            Some(SpecialKind::Trident)
        );
        assert_eq!(
            special("minecraft:trident", FoilType::Standard, false),
            None
        );
        // A flat model of any other item never takes the special path.
        assert_eq!(special("minecraft:shield", FoilType::None, false), None);
    }
}
