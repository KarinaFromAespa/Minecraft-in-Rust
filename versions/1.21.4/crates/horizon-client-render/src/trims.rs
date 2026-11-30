//! Armour trims on worn armour: `EquipmentLayerRenderer`'s trim layer. A
//! trim's texture is `textures/trims/entity/<layer>/<pattern>.png` recoloured
//! by the armor-trims atlas's `paletted_permutations` source: every pixel
//! whose colour is in the base palette `trims/color_palettes/trim_palette`
//! takes the colour at the same index of the material's palette
//! (`trims/color_palettes/<suffix>`), where the suffix is
//! `EquipmentLayerRenderer$TrimSpriteKey.getColorPaletteSuffix`: the trim
//! material's `override_armor_assets` entry for the equipment asset, else
//! its `asset_name` (iron armour with an iron trim uses `iron_darker`). An
//! equipment asset's `trim_overrides` may pick another texture or palette;
//! no vanilla 1.21.4 code reads that key.
use horizon_assets::palette::apply_palette;
use serde_json::Value;
use std::{collections::HashMap, fs, path::Path};

/// Runtime trim slots and the completed ordered requests for their current atlas.
/// A frame with more requests than slots keeps the same final residents as the
/// sequential LRU pass, without decoding and evicting them again every frame.
#[derive(Default)]
pub struct TrimSlots {
    slots: Vec<(String, usize)>,
    atlas_revision: u64,
    prepared: Option<Vec<TrimTexture>>,
}

impl TrimSlots {
    /// The renderer was rebuilt: runtime pixels must be uploaded again.
    pub fn forget(&mut self) {
        self.atlas_revision = 0;
        self.prepared = None;
    }

    pub fn prepare(
        &mut self,
        wanted: Vec<TrimTexture>,
        root: &Path,
        atlas: &mut crate::hud::HudAtlas,
        patches: &mut Vec<crate::font::Patch>,
    ) {
        if self.atlas_revision != atlas.revision {
            for (name, _) in self.slots.drain(..) {
                atlas.sprites.remove(&name);
            }
            self.atlas_revision = atlas.revision;
            self.prepared = None;
        }
        let before = self.slots.len();
        self.slots
            .retain(|(name, _)| atlas.sprites.contains_key(name));
        if before != self.slots.len() {
            self.prepared = None;
        }
        if self.prepared.as_ref() == Some(&wanted) {
            return;
        }
        let mut complete = true;
        for t in &wanted {
            let name = t.sprite();
            if let Some(i) = self.slots.iter().position(|e| e.0 == name) {
                let e = self.slots.remove(i);
                self.slots.push(e);
                continue;
            }
            let Some((w, h, rgba)) = t.generate(root) else {
                complete = false;
                continue;
            };
            let slot =
                match (0..crate::hud::TRIM_SLOTS).find(|i| !self.slots.iter().any(|e| e.1 == *i)) {
                    Some(free) => free,
                    None => {
                        let (old, slot) = self.slots.remove(0);
                        atlas.sprites.remove(&old);
                        slot
                    }
                };
            let Some(area) = atlas.sprites.get(&format!("horizon/trim{slot}")).copied() else {
                complete = false;
                continue;
            };
            if w > area.w || h > area.h {
                complete = false;
                continue;
            }
            let (aw, ah) = (atlas.width as f32, atlas.height as f32);
            let (x, y) = ((area.u0 * aw).round(), (area.v0 * ah).round());
            patches.push(crate::font::Patch {
                x: x as u32,
                y: y as u32,
                width: w,
                height: h,
                rgba,
            });
            atlas.sprites.insert(
                name.clone(),
                crate::hud::Rect {
                    u0: area.u0,
                    v0: area.v0,
                    u1: (x + w as f32) / aw,
                    v1: (y + h as f32) / ah,
                    w,
                    h,
                },
            );
            self.slots.push((name, slot));
        }
        // Failed or not-yet-available textures retain their per-frame retries.
        self.prepared = complete.then_some(wanted);
    }
}

/// An RGBA image: width, height, pixels.
pub type Image = (u32, u32, Vec<u8>);

/// `minecraft:` added to an identifier without a namespace.
fn qualified(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

/// `assets/<namespace>/<folder>/<path><suffix>` of an identifier.
fn asset_path(root: &Path, folder: &str, id: &str, suffix: &str) -> std::path::PathBuf {
    let id = qualified(id);
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", &id));
    root.join("assets")
        .join(namespace)
        .join(folder)
        .join(format!("{path}{suffix}"))
}

/// An equipment asset's `trim_overrides` entry: when the trim matches (`when`'s
/// material and pattern, each optional), use `texture` instead of the
/// pattern's asset id and `palette` (none when absent) as the palette.
/// (No vanilla 1.21.4 code reads that key — vanilla resolves the palette
/// through `TrimMaterial.overrideArmorAssets`, read by
/// `EquipmentLayerRenderer$TrimSpriteKey.getColorPaletteSuffix`.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrimOverride {
    pub material: Option<String>,
    pub pattern: Option<String>,
    pub texture: Option<String>,
    pub palette: Option<String>,
}
impl TrimOverride {
    /// An equipment asset's `trim_overrides` list.
    pub fn list(equipment: &Value) -> Vec<Self> {
        let Some(list) = equipment.get("trim_overrides").and_then(Value::as_array) else {
            return Vec::new();
        };
        let id = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(qualified);
        list.iter()
            .filter_map(|o| {
                let when = o.get("when")?;
                Some(Self {
                    material: id(when, "material"),
                    pattern: id(when, "pattern"),
                    texture: id(o, "texture"),
                    palette: id(o, "palette"),
                })
            })
            .collect()
    }
    /// 1.21.4's `ItemTrimPredicate.matches`: the material and pattern each
    /// match when absent, else by holder set.
    fn matches(&self, material: &str, pattern: &str) -> bool {
        self.material.as_deref().is_none_or(|m| m == material)
            && self.pattern.as_deref().is_none_or(|p| p == pattern)
    }
}

/// One `trim_material` entry: its `asset_name` (the palette suffix, e.g.
/// `gold`) and its `override_armor_assets` (equipment asset id, e.g.
/// `minecraft:gold`, to the suffix to use on that armour, e.g.
/// `gold_darker`).
#[derive(Clone, Debug, Default)]
pub struct TrimMaterial {
    pub asset_name: String,
    pub overrides: HashMap<String, String>,
}

/// The `trim_pattern` (asset id) and `trim_material` registries.
#[derive(Clone, Debug, Default)]
pub struct TrimRegistry {
    patterns: HashMap<String, String>,
    materials: HashMap<String, TrimMaterial>,
}
impl TrimRegistry {
    /// Every `data/<namespace>/trim_pattern` and `trim_material` entry.
    pub fn load(root: &Path) -> Self {
        let mut out = Self::default();
        let Ok(namespaces) = fs::read_dir(root.join("data")) else {
            return out;
        };
        for ns in namespaces.flatten() {
            let namespace = ns.file_name().to_string_lossy().into_owned();
            for (folder, load) in [
                (
                    "trim_pattern",
                    Self::load_pattern as fn(&mut Self, &str, &str, &Value),
                ),
                (
                    "trim_material",
                    Self::load_material as fn(&mut Self, &str, &str, &Value),
                ),
            ] {
                let Ok(files) = fs::read_dir(ns.path().join(folder)) else {
                    continue;
                };
                for f in files.flatten() {
                    let path = f.path();
                    if path.extension().is_none_or(|e| e != "json") {
                        continue;
                    }
                    let Some(value) = fs::read(&path)
                        .ok()
                        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                    else {
                        continue;
                    };
                    let name = path.file_stem().unwrap_or_default().to_string_lossy();
                    load(&mut out, &namespace, &name, &value);
                }
            }
        }
        out
    }
    fn load_pattern(&mut self, namespace: &str, name: &str, value: &Value) {
        if let Some(v) = value.get("asset_id").and_then(Value::as_str) {
            self.patterns
                .insert(format!("{namespace}:{name}"), qualified(v));
        }
    }
    fn load_material(&mut self, namespace: &str, name: &str, value: &Value) {
        let Some(asset_name) = value.get("asset_name").and_then(Value::as_str) else {
            return;
        };
        let overrides = value
            .get("override_armor_assets")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((qualified(k), v.as_str()?.to_owned())))
            .collect();
        self.materials.insert(
            format!("{namespace}:{name}"),
            TrimMaterial {
                asset_name: asset_name.to_owned(),
                overrides,
            },
        );
    }
    #[cfg(test)]
    fn of(patterns: &[(&str, &str)], materials: &[(&str, &str, &[(&str, &str)])]) -> Self {
        Self {
            patterns: patterns
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            materials: materials
                .iter()
                .map(|(k, asset_name, overrides)| {
                    (
                        k.to_string(),
                        TrimMaterial {
                            asset_name: asset_name.to_string(),
                            overrides: overrides
                                .iter()
                                .map(|(k, v)| (k.to_string(), v.to_string()))
                                .collect(),
                        },
                    )
                })
                .collect(),
        }
    }
}

/// The texture and palette of one trim layer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TrimTexture {
    /// `<namespace>:trims/entity/<layer>/<path>`, under `textures/`.
    pub texture: String,
    /// The target palette, `<namespace>:trims/color_palettes/<suffix>`,
    /// under `textures/`; none draws the texture's own colours.
    pub palette: Option<String>,
}
impl TrimTexture {
    /// `EquipmentLayerRenderer$TrimSpriteKey.textureId`: the trim (`material`,
    /// `pattern` registry ids) on the `layer` (`humanoid`,
    /// `humanoid_leggings`...) of the equipment asset `asset`
    /// (`minecraft:diamond`...), with `overrides`. The palette suffix is
    /// the material's `override_armor_assets` entry for that asset, else
    /// its `asset_name` (`TrimSpriteKey.getColorPaletteSuffix`).
    pub fn resolve(
        registry: &TrimRegistry,
        overrides: &[TrimOverride],
        material: &str,
        pattern: &str,
        layer: &str,
        asset: &str,
    ) -> Option<Self> {
        let (material, pattern) = (qualified(material), qualified(pattern));
        let mut texture = registry.patterns.get(&pattern)?.clone();
        let mat = registry.materials.get(&material)?;
        let suffix = mat
            .overrides
            .get(&qualified(asset))
            .map(String::as_str)
            .unwrap_or(&mat.asset_name);
        let (namespace, _) = material.split_once(':').unwrap_or(("minecraft", &material));
        let mut palette = Some(format!("{namespace}:trims/color_palettes/{suffix}"));
        if let Some(o) = overrides.iter().find(|o| o.matches(&material, &pattern)) {
            if let Some(t) = &o.texture {
                texture.clone_from(t);
            }
            palette.clone_from(&o.palette);
        }
        let (namespace, path) = texture.split_once(':')?;
        Some(Self {
            texture: format!("{namespace}:trims/entity/{layer}/{path}"),
            palette,
        })
    }
    /// The atlas sprite name the generated texture is stored under.
    pub fn sprite(&self) -> String {
        format!(
            "horizon/trim/{}/{}",
            self.texture,
            self.palette.as_deref().unwrap_or("-")
        )
    }
    /// `PalettedPermutations.createPaletteMapping`: the texture with its base
    /// palette's colours swapped for the target palette's (unchanged when a
    /// palette is missing or the sizes differ). The base palette is the
    /// texture's `palette` metadata section when it has one, else
    /// `trims/color_palettes/trim_palette` — 1.21.4's trim textures carry
    /// no metadata. None when the texture itself is missing.
    pub fn generate(&self, root: &Path) -> Option<Image> {
        let path = asset_path(root, "textures", &self.texture, ".png");
        let (w, h, pixels) = crate::hud::decode(&path).ok()?;
        let Some(palette) = &self.palette else {
            return Some((w, h, pixels));
        };
        let base = horizon_core::prepared_files::read(&path.with_extension("png.mcmeta"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|m| {
                m.get("palette")?
                    .get("base_palette")?
                    .as_str()
                    .map(str::to_owned)
            })
            .or_else(|| Some("minecraft:trims/color_palettes/trim_palette".to_owned()));
        let load = |id: &str| {
            crate::hud::decode(&asset_path(root, "textures", id, ".png"))
                .ok()
                .map(|(_, _, p)| argb(&p))
        };
        let mut mapped = argb(&pixels);
        if let (Some(key), Some(target)) = (base.as_deref().and_then(load), load(palette)) {
            // Different sizes: PaletteMapping.NONE, the texture as it is.
            let _ = apply_palette(&mut mapped, &key, &target);
        }
        let out = mapped
            .iter()
            .flat_map(|p| {
                let [a, r, g, b] = p.to_be_bytes();
                [r, g, b, a]
            })
            .collect();
        Some((w, h, out))
    }
}

fn argb(rgba: &[u8]) -> Vec<u32> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]]))
        .collect()
}

/// The largest trim texture of the resources (the size of the atlas's trim
/// slots), at least vanilla's 64x32.
pub fn slot_size(root: &Path) -> (u32, u32) {
    let mut size = (64, 32);
    let Ok(namespaces) = fs::read_dir(root.join("assets")) else {
        return size;
    };
    for ns in namespaces.flatten() {
        let Ok(layers) = fs::read_dir(ns.path().join("textures/trims/entity")) else {
            continue;
        };
        for layer in layers.flatten() {
            for f in fs::read_dir(layer.path()).into_iter().flatten().flatten() {
                let path = f.path();
                if path.extension().is_some_and(|e| e == "png")
                    && let Some((w, h)) = png_size(&path)
                {
                    size = (size.0.max(w.min(512)), size.1.max(h.min(512)));
                }
            }
        }
    }
    size
}

/// The width and height in a PNG's IHDR chunk.
fn png_size(path: &Path) -> Option<(u32, u32)> {
    let head: [u8; 24] = horizon_core::prepared_files::read_head(path, 24)
        .ok()?
        .try_into()
        .ok()?;
    let be = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap());
    (&head[12..16] == b"IHDR").then(|| (be(16), be(20)))
}

#[cfg(test)]
mod slots_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> TrimRegistry {
        TrimRegistry::of(
            &[("minecraft:coast", "minecraft:coast")],
            &[
                (
                    "minecraft:iron",
                    "iron",
                    &[("minecraft:iron", "iron_darker")],
                ),
                (
                    "minecraft:gold",
                    "gold",
                    &[("minecraft:gold", "gold_darker")],
                ),
            ],
        )
    }

    #[test]
    fn material_palette_and_layer_folder() {
        // `TrimSpriteKey.getColorPaletteSuffix`: the material's override
        // for the equipment asset, else its asset name.
        let resolve = |asset: &str| {
            TrimTexture::resolve(
                &registry(),
                &[],
                "minecraft:gold",
                "minecraft:coast",
                "humanoid_leggings",
                asset,
            )
            .unwrap()
        };
        let t = resolve("minecraft:leather");
        assert_eq!(t.texture, "minecraft:trims/entity/humanoid_leggings/coast");
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold")
        );
        assert_eq!(
            resolve("minecraft:gold").palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold_darker")
        );
        // Unknown registry entries draw nothing.
        assert!(
            TrimTexture::resolve(
                &registry(),
                &[],
                "minecraft:wood",
                "minecraft:coast",
                "humanoid",
                "minecraft:leather"
            )
            .is_none()
        );
    }

    #[test]
    fn equipment_overrides_pick_the_darker_palette() {
        let iron = serde_json::json!({"trim_overrides": [
            {"palette": "minecraft:trims/color_palettes/iron_darker", "when": {"material": "minecraft:iron"}},
        ]});
        let overrides = TrimOverride::list(&iron);
        let resolve = |m| {
            TrimTexture::resolve(
                &registry(),
                &overrides,
                m,
                "coast",
                "humanoid",
                "minecraft:leather",
            )
            .unwrap()
        };
        assert_eq!(
            resolve("iron").palette.as_deref(),
            Some("minecraft:trims/color_palettes/iron_darker")
        );
        assert_eq!(
            resolve("gold").palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold")
        );
        // An override without a palette leaves the texture's own colours.
        let plain = TrimOverride::list(&serde_json::json!({"trim_overrides": [
            {"texture": "minecraft:other", "when": {"pattern": "minecraft:coast"}},
        ]}));
        let t = TrimTexture::resolve(
            &registry(),
            &plain,
            "gold",
            "coast",
            "humanoid",
            "minecraft:leather",
        )
        .unwrap();
        assert_eq!(t.texture, "minecraft:trims/entity/humanoid/other");
        assert_eq!(t.palette, None);
    }

    fn write_png(path: &Path, pixels: &[[u8; 4]]) {
        let mut data = Vec::new();
        let mut enc = png::Encoder::new(&mut data, pixels.len() as u32, 1);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&pixels.concat()).unwrap();
        drop(writer);
        fs::write(path, data).unwrap();
    }

    /// A 1.21.4-form resource root: `trim_material` entries carry
    /// `asset_name` and `override_armor_assets`, no `palette_id`, and the
    /// palettes live under `textures/trims/color_palettes/`.
    #[test]
    fn trim_material_files_drive_the_palette() {
        let root = std::env::temp_dir().join(format!("horizon-trim-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in [
            "data/minecraft/trim_material",
            "data/minecraft/trim_pattern",
            "assets/minecraft/textures/trims/entity/humanoid",
            "assets/minecraft/textures/trims/color_palettes",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(
            root.join("data/minecraft/trim_material/gold.json"),
            r#"{"asset_name": "gold", "override_armor_assets": {"minecraft:gold": "gold_darker"}}"#,
        )
        .unwrap();
        fs::write(
            root.join("data/minecraft/trim_material/iron.json"),
            r#"{"asset_name": "iron", "override_armor_assets": {"minecraft:iron": "iron_darker"}}"#,
        )
        .unwrap();
        fs::write(
            root.join("data/minecraft/trim_pattern/coast.json"),
            r#"{"asset_id": "minecraft:coast"}"#,
        )
        .unwrap();
        // The trim texture's pixels are its base palette's colours; the
        // palettes are the same two colours in a different order.
        let base = [[255u8, 0, 0, 255], [0, 255, 0, 255]];
        let gold = [[255u8, 215, 0, 255], [184, 134, 11, 255]];
        let darker = [[139u8, 105, 20, 255], [101, 67, 33, 255]];
        write_png(
            &root.join("assets/minecraft/textures/trims/entity/humanoid/coast.png"),
            &base,
        );
        write_png(
            &root.join("assets/minecraft/textures/trims/color_palettes/trim_palette.png"),
            &base,
        );
        write_png(
            &root.join("assets/minecraft/textures/trims/color_palettes/gold.png"),
            &gold,
        );
        write_png(
            &root.join("assets/minecraft/textures/trims/color_palettes/gold_darker.png"),
            &darker,
        );

        let registry = TrimRegistry::load(&root);
        let resolve = |asset: &str| {
            TrimTexture::resolve(
                &registry,
                &[],
                "minecraft:gold",
                "minecraft:coast",
                "humanoid",
                asset,
            )
            .unwrap()
        };
        // Leather armour: the asset name's palette, recoloured gold.
        let t = resolve("minecraft:leather");
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold")
        );
        let (_, _, pixels) = t.generate(&root).unwrap();
        assert_eq!(pixels, gold.concat());
        // Gold armour: the override's darker palette.
        let t = resolve("minecraft:gold");
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold_darker")
        );
        let (_, _, pixels) = t.generate(&root).unwrap();
        assert_eq!(pixels, darker.concat());
        // Iron has an override too, but only for iron armour: on gold
        // armour it uses its own asset name.
        let t = TrimTexture::resolve(
            &registry,
            &[],
            "minecraft:iron",
            "minecraft:coast",
            "humanoid",
            "minecraft:gold",
        )
        .unwrap();
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/iron")
        );
        // On iron armour the override applies.
        let t = TrimTexture::resolve(
            &registry,
            &[],
            "minecraft:iron",
            "minecraft:coast",
            "humanoid",
            "minecraft:iron",
        )
        .unwrap();
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/iron_darker")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn vanilla_trims_are_recoloured() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/horizon-client/1.21.4");
        if !root.join("assets/minecraft/textures/trims").is_dir() {
            return;
        }
        let registry = TrimRegistry::load(&root);
        let t = TrimTexture::resolve(
            &registry,
            &[],
            "minecraft:gold",
            "minecraft:coast",
            "humanoid",
            "minecraft:leather",
        )
        .unwrap();
        let (w, h, gold) = t.generate(&root).unwrap();
        assert_eq!((w, h), (64, 32));
        let plain = TrimTexture {
            palette: None,
            ..t.clone()
        };
        let (_, _, grey) = plain.generate(&root).unwrap();
        // Every opaque pixel of the grey pattern takes a gold palette colour.
        let gold_palette = argb(
            &crate::hud::decode(
                &root.join("assets/minecraft/textures/trims/color_palettes/gold.png"),
            )
            .unwrap()
            .2,
        );
        let mut opaque = 0;
        for (g, c) in grey.chunks(4).zip(gold.chunks(4)) {
            if g[3] != 0 {
                opaque += 1;
                let c = u32::from_be_bytes([0xFF, c[0], c[1], c[2]]);
                assert!(gold_palette.contains(&c), "{c:08x}");
            }
        }
        assert!(opaque > 0);
        assert_eq!(slot_size(&root), (64, 32));
    }
}
