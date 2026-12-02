//! Baking of item models: a cuboid model's quads, or the layer extrusion of
//! `builtin/generated` (`ItemModelGenerator`), with the display transforms
//! and render properties a `CuboidItemModelWrapper` keeps.
use crate::{
    bake::{ModelQuad, bake_block_model, bake_flat_face},
    item_model::DisplayContext,
    json::Result,
    math::{Mat4, quaternion_xyz},
    model::{Direction, DisplayTransform, GuiLight, ItemTransform, Material},
    resolve::{ModelLibrary, ResolvedCuboidModel},
};
use std::f32::consts::PI;

pub const MISSING_SPRITE: &str = "minecraft:missingno";

/// The alpha of every unique animation frame of a sprite.
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteMask {
    pub width: usize,
    pub height: usize,
    /// `frames[f][y * width + x]` is true for alpha 0.
    pub frames: Vec<Vec<bool>>,
}
impl SpriteMask {
    pub fn opaque(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            frames: vec![vec![false; width * height]],
        }
    }
    fn transparent(&self, frame: usize, x: i64, y: i64) -> bool {
        if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
            return true;
        }
        self.frames[frame][y as usize * self.width + x as usize]
    }
}
/// The sprites of the item and block atlases.
pub trait SpriteLookup {
    /// `None` when the sprite is in neither atlas (the missing sprite stands in).
    fn mask(&self, sprite: &str) -> Option<SpriteMask>;
}

#[derive(Clone, Debug)]
pub struct BakedItemModel {
    /// `QuadCollection.getAll`: unculled quads, then north, south, east,
    /// west, up and down. Empty for a `BuiltInModel`: vanilla's
    /// `getQuads` returns nothing and the block-entity renderer draws it.
    pub quads: Vec<ModelQuad>,
    /// `BuiltInModel.isCustomRenderer`: the model bakes from
    /// `builtin/entity` and must be drawn by the block-entity renderer,
    /// never as quads.
    pub custom_renderer: bool,
    /// `gui_light: side`.
    pub uses_block_light: bool,
    pub particle: Material,
    /// By [`crate::model::DISPLAY_CONTEXTS`]; `None` is `NO_TRANSFORM`.
    pub transforms: [Option<ItemTransform>; 9],
}

fn context_index(context: DisplayContext) -> Option<usize> {
    Some(match context {
        DisplayContext::None => return None,
        DisplayContext::ThirdPersonLeftHand => 0,
        DisplayContext::ThirdPersonRightHand => 1,
        DisplayContext::FirstPersonLeftHand => 2,
        DisplayContext::FirstPersonRightHand => 3,
        DisplayContext::Head => 4,
        DisplayContext::Gui => 5,
        DisplayContext::Ground => 6,
        DisplayContext::Fixed => 7,
        DisplayContext::OnShelf => 8,
    })
}
impl BakedItemModel {
    /// `ItemTransforms.getTransform`.
    pub fn transform(&self, context: DisplayContext) -> Option<&ItemTransform> {
        context_index(context).and_then(|i| self.transforms[i].as_ref())
    }
    /// `ItemTransform.apply` (`ItemRenderer.renderItemModelRaw`): the display transform followed by
    /// the item model's own local transformation.
    pub fn layer_matrix(&self, context: DisplayContext, local: &Mat4) -> Mat4 {
        item_transform_matrix(self.transform(context), context.left_hand()).mul(local)
    }
}
/// `ItemTransform.apply` on an identity pose.
pub fn item_transform_matrix(transform: Option<&ItemTransform>, left_hand: bool) -> Mat4 {
    let Some(t) = transform else {
        return Mat4::IDENTITY.translate([-0.5, -0.5, -0.5]);
    };
    let (tx, ry, rz) = if left_hand {
        (-t.translation[0], -t.rotation[1], -t.rotation[2])
    } else {
        (t.translation[0], t.rotation[1], t.rotation[2])
    };
    let radians = PI / 180.0;
    Mat4::IDENTITY
        .translate([tx, t.translation[1], t.translation[2]])
        .rotate(quaternion_xyz(
            t.rotation[0] * radians,
            ry * radians,
            rz * radians,
        ))
        .scale(t.scale)
        .translate([-0.5, -0.5, -0.5])
}

/// Bake the top geometry of `name` the way `CuboidItemModelWrapper` does.
pub fn bake_item_model(
    library: &ModelLibrary,
    sprites: &dyn SpriteLookup,
    name: &str,
) -> Result<BakedItemModel> {
    let model = library
        .resolve(name)
        .or_else(|_| library.resolve(crate::resolve::MISSING_MODEL))?;
    bake_resolved(&model, sprites)
}

/// Bake an already resolved model, e.g. one from
/// [`ModelLibrary::resolve_with_textures`].
pub fn bake_resolved(
    model: &ResolvedCuboidModel,
    sprites: &dyn SpriteLookup,
) -> Result<BakedItemModel> {
    let known = |sprite: &str| sprite == MISSING_SPRITE || sprites.mask(sprite).is_some();
    let material = |m: &Material| {
        if known(&m.sprite) {
            m.clone()
        } else {
            Material {
                sprite: MISSING_SPRITE.to_owned(),
                force_translucent: m.force_translucent,
            }
        }
    };
    let quads = if model.uses_block_entity_renderer() {
        // `BuiltInModel`: no quads at all — the particle, transforms and
        // `gui_light` above still come from the model itself.
        Vec::new()
    } else if model.uses_item_generator() {
        let mut quads = Vec::new();
        for (layer, slot) in ["layer0", "layer1", "layer2", "layer3", "layer4"]
            .into_iter()
            .enumerate()
        {
            let Some(m) = model.material(slot)? else {
                break;
            };
            let m = material(m);
            let mask = if m.sprite == MISSING_SPRITE {
                SpriteMask::opaque(16, 16)
            } else {
                sprites
                    .mask(&m.sprite)
                    .unwrap_or_else(|| SpriteMask::opaque(16, 16))
            };
            quads.extend(extrude_layer(&mask, &m, layer as i32)?);
        }
        quads
    } else {
        let mut quads =
            bake_block_model(model, crate::bake::BlockModelTransform::new([0; 3], false))?;
        for q in &mut quads {
            q.material = material(&q.material);
        }
        // `QuadCollection.Builder.build`: unculled, then each culled direction.
        let mut ordered: Vec<ModelQuad> =
            quads.iter().filter(|q| q.cull.is_none()).cloned().collect();
        for side in [
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
            Direction::Up,
            Direction::Down,
        ] {
            ordered.extend(quads.iter().filter(|q| q.cull == Some(side)).cloned());
        }
        ordered
    };
    // `resolveParticleMaterial`: a missing `particle` slot is the missing sprite.
    let particle = model.material("particle")?.map_or_else(
        || Material {
            sprite: MISSING_SPRITE.to_owned(),
            force_translucent: false,
        },
        material,
    );
    let transforms = std::array::from_fn(|i| match &model.display.contexts[i] {
        DisplayTransform::Explicit(Some(t)) => Some(t.clone()),
        _ => None,
    });
    Ok(BakedItemModel {
        quads,
        custom_renderer: model.uses_block_entity_renderer(),
        uses_block_light: model.gui_light == GuiLight::Side,
        particle,
        transforms,
    })
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Side {
    Up,
    Down,
    Left,
    Right,
}
impl Side {
    fn step(self) -> (i64, i64) {
        match self {
            Self::Up => (0, 1),
            Self::Down => (0, -1),
            Self::Left => (1, 0),
            Self::Right => (-1, 0),
        }
    }
    fn direction(self) -> Direction {
        match self {
            Self::Up => Direction::Up,
            Self::Down => Direction::Down,
            Self::Left => Direction::East,
            Self::Right => Direction::West,
        }
    }
    /// `SpanFacing.isHorizontal`: the up/down facings run along x, the
    /// left/right facings along y.
    fn is_horizontal(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }
}

/// `ItemModelGenerator.generateBlockModel` for one layer: the front and
/// back faces (`processFrames`), then one thin face per span of pixels
/// sharing an opaque/transparent edge (`getSpans` merges every pixel with
/// the same facing and anchor into one min/max span, gaps included;
/// `createSideElements` turns each span into a thin element). The UVs are
/// the span's exact pixel bounds, with no inset. Spans collect across
/// animation frames, as vanilla builds one span list for the whole sprite.
fn extrude_layer(mask: &SpriteMask, material: &Material, layer: i32) -> Result<Vec<ModelQuad>> {
    let from = [0.0, 0.0, 7.5];
    let to = [16.0, 16.0, 8.5];
    let mut quads = vec![
        bake_flat_face(
            from,
            to,
            [0.0, 0.0, 16.0, 16.0],
            Direction::South,
            material.clone(),
            layer,
        )?,
        bake_flat_face(
            from,
            to,
            [16.0, 0.0, 0.0, 16.0],
            Direction::North,
            material.clone(),
            layer,
        )?,
    ];
    let (width, height) = (mask.width as i64, mask.height as i64);
    let x_scale = 16.0 / mask.width as f32;
    let y_scale = 16.0 / mask.height as f32;
    // A span: one facing, the coordinate along the edge (min..=max) and the
    // anchor coordinate across it.
    struct Span {
        facing: Side,
        min: i64,
        max: i64,
        anchor: i64,
    }
    let mut spans: Vec<Span> = Vec::new();
    for frame in 0..mask.frames.len() {
        for y in 0..height {
            for x in 0..width {
                if mask.transparent(frame, x, y) {
                    continue;
                }
                for side in [Side::Up, Side::Down, Side::Left, Side::Right] {
                    let (sx, sy) = side.step();
                    if !mask.transparent(frame, x - sx, y - sy) {
                        continue;
                    }
                    let (anchor, along) = if side.is_horizontal() { (y, x) } else { (x, y) };
                    match spans
                        .iter_mut()
                        .find(|s| s.facing == side && s.anchor == anchor)
                    {
                        Some(span) => {
                            span.min = span.min.min(along);
                            span.max = span.max.max(along);
                        }
                        None => spans.push(Span {
                            facing: side,
                            min: along,
                            max: along,
                            anchor,
                        }),
                    }
                }
            }
        }
    }
    for span in spans {
        let (min, max, anchor) = (span.min as f32, span.max as f32, span.anchor as f32);
        // `createSideElements`: the element's y coordinates are flipped
        // (16 - y) while the UV v coordinates are not.
        let (from, to, uv) = match span.facing {
            Side::Up => (
                [min * x_scale, 16.0 - anchor * y_scale, 7.5],
                [(max + 1.0) * x_scale, 16.0 - anchor * y_scale, 8.5],
                [
                    min * x_scale,
                    anchor * y_scale,
                    (max + 1.0) * x_scale,
                    (anchor + 1.0) * y_scale,
                ],
            ),
            Side::Down => (
                [min * x_scale, 16.0 - (anchor + 1.0) * y_scale, 7.5],
                [(max + 1.0) * x_scale, 16.0 - (anchor + 1.0) * y_scale, 8.5],
                [
                    min * x_scale,
                    anchor * y_scale,
                    (max + 1.0) * x_scale,
                    (anchor + 1.0) * y_scale,
                ],
            ),
            Side::Left => (
                [anchor * x_scale, 16.0 - min * y_scale, 7.5],
                [anchor * x_scale, 16.0 - (max + 1.0) * y_scale, 8.5],
                [
                    anchor * x_scale,
                    (max + 1.0) * y_scale,
                    (anchor + 1.0) * x_scale,
                    min * y_scale,
                ],
            ),
            Side::Right => (
                [(anchor + 1.0) * x_scale, 16.0 - min * y_scale, 7.5],
                [(anchor + 1.0) * x_scale, 16.0 - (max + 1.0) * y_scale, 8.5],
                [
                    anchor * x_scale,
                    (max + 1.0) * y_scale,
                    (anchor + 1.0) * x_scale,
                    min * y_scale,
                ],
            ),
        };
        quads.push(bake_flat_face(
            from,
            to,
            uv,
            span.facing.direction(),
            material.clone(),
            layer,
        )?);
    }
    Ok(quads)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CuboidModel, TextureSlot};
    use std::collections::BTreeMap;

    /// The stick: 2x2 with one transparent pixel. `item/cit`: one opaque pixel, so a bake
    /// shows whose mask it extruded. The shield and chest particles are opaque too.
    struct Sprites;
    impl SpriteLookup for Sprites {
        fn mask(&self, sprite: &str) -> Option<SpriteMask> {
            match sprite {
                "minecraft:item/stick" => Some(SpriteMask {
                    width: 2,
                    height: 2,
                    frames: vec![vec![true, false, false, false]],
                }),
                "horizon_cit:item/cit" => Some(SpriteMask {
                    width: 1,
                    height: 1,
                    frames: vec![vec![false]],
                }),
                "minecraft:block/dark_oak_planks" | "minecraft:block/oak_planks" => {
                    Some(SpriteMask::opaque(16, 16))
                }
                _ => None,
            }
        }
    }
    fn library() -> ModelLibrary {
        ModelLibrary::with_item_generator(BTreeMap::from(
            [
                ("item/generated", r#"{"parent":"builtin/generated","display":{"gui":{"scale":[2,2,2]}}}"#),
                ("item/stick", r#"{"parent":"item/generated","textures":{"layer0":"item/stick"}}"#),
                ("horizon:loop", r#"{"parent":"horizon:loop2"}"#),
                ("horizon:loop2", r#"{"parent":"horizon:loop"}"#),
                ("block/slab", r##"{"textures":{"particle":"#side","side":"block/absent"},"elements":[{"from":[0,0,0],"to":[16,8,16],"faces":{"up":{"texture":"#side"},"down":{"texture":"#side","cullface":"down"}}}]}"##),
                // Verbatim from the 1.21.3 client jar
                // (`assets/minecraft/models/item/shield.json`): parent
                // `builtin/entity`, `gui_light: front`.
                ("item/shield", r#"{"parent": "builtin/entity", "gui_light": "front", "textures": {"particle": "block/dark_oak_planks"}, "display": {"thirdperson_righthand": {"rotation": [ 0, 90, 0 ], "translation": [ 10, 6, -4 ], "scale": [ 1, 1, 1 ]}, "thirdperson_lefthand": {"rotation": [ 0, 90, 0 ], "translation": [ 10, 6, 12 ], "scale": [ 1, 1, 1 ]}, "firstperson_righthand": {"rotation": [ 0, 180, 5 ], "translation": [ -10, 2, -10 ], "scale": [ 1.25, 1.25, 1.25 ]}, "firstperson_lefthand": {"rotation": [ 0, 180, 5 ], "translation": [ 10, 0, -10 ], "scale": [ 1.25, 1.25, 1.25 ]}, "gui": {"rotation": [ 15, -25, -5 ], "translation": [ 2, 3, 0 ], "scale": [ 0.65, 0.65, 0.65 ]}, "fixed": {"rotation": [ 0, 180, 0 ], "translation": [ -4.5, 4.5, -5], "scale":[ 0.55, 0.55, 0.55]}, "ground": {"rotation": [ 0, 0, 0 ], "translation": [ 2, 4, 2], "scale":[ 0.25, 0.25, 0.25]}}, "overrides": [{"predicate": {"blocking": 1}, "model": "item/shield_blocking"}]}"#),
                // Verbatim from the 1.21.3 client jar
                // (`assets/minecraft/models/item/chest.json`): parent
                // `builtin/entity`, no `gui_light` of its own.
                ("item/chest", r#"{"parent": "builtin/entity", "textures": {"particle": "block/oak_planks"}, "display": {"gui": {"rotation": [ 30, 45, 0 ], "translation": [ 0, 0, 0], "scale":[ 0.625, 0.625, 0.625 ]}, "ground": {"rotation": [ 0, 0, 0 ], "translation": [ 0, 3, 0], "scale":[ 0.25, 0.25, 0.25 ]}, "head": {"rotation": [ 0, 180, 0 ], "translation": [ 0, 0, 0], "scale":[ 1, 1, 1]}, "fixed": {"rotation": [ 0, 180, 0 ], "translation": [ 0, 0, 0], "scale":[ 0.5, 0.5, 0.5 ]}, "thirdperson_righthand": {"rotation": [ 75, 315, 0 ], "translation": [ 0, 2.5, 0], "scale": [ 0.375, 0.375, 0.375 ]}, "firstperson_righthand": {"rotation": [ 0, 315, 0 ], "translation": [ 0, 0, 0], "scale": [ 0.4, 0.4, 0.4 ]}}}"#),
            ]
            .map(|(name, json)| (name.to_owned(), CuboidModel::from_json(json).unwrap())),
        ))
        .unwrap()
    }
    #[test]
    fn baking_by_name_falls_back_to_the_missing_model() {
        let library = library();
        // Front, back, and the 6 spans around the L of 3 opaque pixels:
        // its 8 unit edges merge into 6 spans (`ItemModelGenerator`
        // merges every pixel with the same facing and anchor into one
        // min/max span, gaps included — the two Down edges share an
        // anchor, as do the two Right edges).
        let stick = bake_item_model(&library, &Sprites, "item/stick").unwrap();
        assert_eq!(stick.quads.len(), 8);
        // An unknown sprite bakes as the missing sprite.
        let slab = bake_item_model(&library, &Sprites, "block/slab").unwrap();
        assert_eq!(slab.quads.len(), 2);
        assert_eq!(slab.particle.sprite, MISSING_SPRITE);
        // A cyclic chain, an error to `resolve`, bakes as the missing cube.
        let cyclic = bake_item_model(&library, &Sprites, "horizon:loop").unwrap();
        assert_eq!(cyclic.quads.len(), 6);
        assert!(
            cyclic
                .quads
                .iter()
                .all(|q| q.material.sprite == MISSING_SPRITE)
        );
    }
    #[test]
    fn replaced_layer_bakes_with_its_own_sprite() {
        let library = library();
        let child = BTreeMap::from([(
            "layer0".to_owned(),
            TextureSlot::Material(Material {
                sprite: "horizon_cit:item/cit".to_owned(),
                force_translucent: false,
            }),
        )]);
        let model = library.resolve_with_textures("item/stick", &child).unwrap();
        let baked = bake_resolved(&model, &Sprites).unwrap();
        // The CIT sprite's own mask, one opaque pixel: front, back and 4 edges.
        assert_eq!(baked.quads.len(), 6);
        assert!(
            baked
                .quads
                .iter()
                .all(|q| q.material.sprite == "horizon_cit:item/cit")
        );
        assert_eq!(baked.particle.sprite, "horizon_cit:item/cit");
        assert_eq!(baked.transforms[5].as_ref().unwrap().scale, [2.0; 3]);
    }
    /// `BuiltInModel`: a `builtin/entity` item bakes to no quads at all, with
    /// `isCustomRenderer`, while keeping its particle, display transforms
    /// and `gui_light` — the shield's own `front` against the chest, which
    /// inherits the marker's `side` and so uses block light. Before the
    /// marker was registered both baked as the missing cube (6 quads).
    #[test]
    fn builtin_entity_models_bake_as_custom_renderer_without_quads() {
        let library = library();
        let shield = bake_item_model(&library, &Sprites, "item/shield").unwrap();
        assert!(shield.quads.is_empty(), "a BuiltInModel has no quads");
        assert!(shield.custom_renderer);
        assert!(!shield.uses_block_light, "shield.json sets gui_light front");
        assert_eq!(shield.particle.sprite, "minecraft:block/dark_oak_planks");
        assert_eq!(
            shield.transforms[5].as_ref().unwrap().scale,
            [0.65, 0.65, 0.65]
        );
        let chest = bake_item_model(&library, &Sprites, "item/chest").unwrap();
        assert!(chest.quads.is_empty(), "a BuiltInModel has no quads");
        assert!(chest.custom_renderer);
        assert!(
            chest.uses_block_light,
            "chest inherits the marker's side light"
        );
        assert_eq!(chest.particle.sprite, "minecraft:block/oak_planks");
        assert_eq!(
            chest.transforms[5].as_ref().unwrap().scale,
            [0.625, 0.625, 0.625]
        );
        // The flat items beside them are untouched.
        let stick = bake_item_model(&library, &Sprites, "item/stick").unwrap();
        assert_eq!(stick.quads.len(), 8);
        assert!(!stick.custom_renderer);
    }
}
