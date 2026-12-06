//! Armour trims on worn armour: `HumanoidArmorLayer`'s trim layer in 1.21.1.
//! A trim's texture is `textures/trims/models/armor/<pattern>.png` recoloured
//! by the atlas's paletted permutations (`atlases/armor_trims.json`): every
//! pixel whose colour is in the base palette (`trims/color_palettes/
//! trim_palette`) takes the colour at the same index of the material's
//! palette (`trims/color_palettes/<suffix>`), where the suffix is the
//! material's `override_armor_materials` entry for the worn armour's material
//! (iron armour with an iron trim uses `iron_darker`) or the material's
//! `asset_name` (`ArmorTrim.getColorPaletteSuffix`).
//!
//! Which file: `ArmorTrim.innerTexture` (the legs slot, whose model is the
//! inner one) is `trims/models/armor/<pattern>_<suffix>`;
//! `outerTexture` (head, chest, feet) is
//! `trims/models/armor/<pattern>_leggings_<suffix>`. The `_leggings` infix
//! sits on the outer texture, not the leggings slot's — the files are the
//! same art as 1.21.2's `trims/entity/humanoid/<pattern>` and
//! `trims/entity/humanoid_leggings/<pattern>` (byte-identical), only the
//! paths moved in 1.21.2, when `innerTexture`/`outerTexture` became
//! `getTexture(LayerType, ResourceLocation)`.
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

/// One `trim_material` entry: its palette suffix (`asset_name`) and its
/// per-armour-material palette overrides (`override_armor_materials`:
/// armour-material id -> suffix, e.g. `minecraft:iron` -> `iron_darker`).
#[derive(Clone, Debug, Default)]
pub struct TrimMaterialInfo {
    pub asset_name: String,
    pub overrides: HashMap<String, String>,
}

/// The `trim_pattern` (asset id) and `trim_material` registries.
#[derive(Clone, Debug, Default)]
pub struct TrimRegistry {
    patterns: HashMap<String, String>,
    materials: HashMap<String, TrimMaterialInfo>,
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
            if let Ok(files) = fs::read_dir(ns.path().join("trim_pattern")) {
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
                    if let Some(v) = value.get("asset_id").and_then(Value::as_str) {
                        let name = path.file_stem().unwrap_or_default().to_string_lossy();
                        out.patterns
                            .insert(format!("{namespace}:{name}"), qualified(v));
                    }
                }
            }
            let Ok(files) = fs::read_dir(ns.path().join("trim_material")) else {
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
                let Some(asset_name) = value.get("asset_name").and_then(Value::as_str) else {
                    continue;
                };
                let overrides = value
                    .get("override_armor_materials")
                    .and_then(Value::as_object)
                    .map(|o| {
                        o.iter()
                            .filter_map(|(k, v)| Some((qualified(k), v.as_str()?.to_owned())))
                            .collect()
                    })
                    .unwrap_or_default();
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                out.materials.insert(
                    format!("{namespace}:{name}"),
                    TrimMaterialInfo {
                        asset_name: asset_name.to_owned(),
                        overrides,
                    },
                );
            }
        }
        out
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
                        TrimMaterialInfo {
                            asset_name: asset_name.to_string(),
                            overrides: overrides
                                .iter()
                                .map(|(m, s)| (m.to_string(), s.to_string()))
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
    /// `<namespace>:trims/models/armor/<path>` (or `<path>_leggings`), under `textures/`.
    pub texture: String,
    /// The target palette under `textures/trims/color_palettes/`; none draws
    /// the texture's own colours.
    pub palette: Option<String>,
}
impl TrimTexture {
    /// `ArmorTrim.innerTexture` / `outerTexture` in 1.21.1: the trim
    /// (`material`, `pattern` registry ids) on the `layer` (`humanoid`,
    /// `humanoid_leggings`) of armour of `armor_material` (the worn item's
    /// `ArmorItem` material id, e.g. `minecraft:iron`; none when unknown).
    pub fn resolve(
        registry: &TrimRegistry,
        material: &str,
        pattern: &str,
        layer: &str,
        armor_material: Option<&str>,
    ) -> Option<Self> {
        let (material, pattern) = (qualified(material), qualified(pattern));
        let pattern = registry.patterns.get(&pattern)?.clone();
        let info = registry.materials.get(&material)?;
        // `getColorPaletteSuffix`: the override for this armour's material,
        // else the material's asset name.
        let suffix = armor_material
            .map(qualified)
            .and_then(|m| info.overrides.get(&m))
            .unwrap_or(&info.asset_name);
        let (namespace, path) = pattern.split_once(':')?;
        // `HumanoidArmorLayer.renderTrim`: the legs slot uses the inner
        // model, hence `innerTexture` (no `_leggings`); every other slot
        // uses the outer model, hence `outerTexture` (`_leggings`).
        let texture = if layer == "humanoid_leggings" {
            format!("{namespace}:trims/models/armor/{path}")
        } else {
            format!("{namespace}:trims/models/armor/{path}_leggings")
        };
        Some(Self {
            texture,
            palette: Some(format!("minecraft:trims/color_palettes/{suffix}")),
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
    /// `PalettedTextureManager.prepareSlot` in 1.21.1's form: the texture
    /// with its base palette's colours swapped for the target palette's
    /// (`armor_trims.json`'s `palette_key`, `trims/color_palettes/
    /// trim_palette`, is the base). None when the texture itself is missing.
    pub fn generate(&self, root: &Path) -> Option<Image> {
        let path = asset_path(root, "textures", &self.texture, ".png");
        let (w, h, pixels) = crate::hud::decode(&path).ok()?;
        let Some(palette) = &self.palette else {
            return Some((w, h, pixels));
        };
        let load = |id: &str| {
            crate::hud::decode(&asset_path(root, "textures", id, ".png"))
                .ok()
                .map(|(_, _, p)| argb(&p))
        };
        let mut mapped = argb(&pixels);
        if let (Some(key), Some(target)) = (
            load("minecraft:trims/color_palettes/trim_palette"),
            load(palette),
        ) {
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
        let Ok(files) = fs::read_dir(ns.path().join("textures/trims/models/armor")) else {
            continue;
        };
        for f in files.flatten() {
            let path = f.path();
            if path.extension().is_some_and(|e| e == "png")
                && let Some((w, h)) = png_size(&path)
            {
                size = (size.0.max(w.min(512)), size.1.max(h.min(512)));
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
                ("minecraft:gold", "gold", &[]),
            ],
        )
    }

    #[test]
    fn material_palette_and_layer_folder() {
        // `HumanoidArmorLayer.renderTrim`: the legs slot takes the inner
        // texture, every other slot the outer (`_leggings`) one.
        let t = TrimTexture::resolve(
            &registry(),
            "minecraft:gold",
            "minecraft:coast",
            "humanoid_leggings",
            None,
        )
        .unwrap();
        assert_eq!(t.texture, "minecraft:trims/models/armor/coast");
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold")
        );
        let t = TrimTexture::resolve(
            &registry(),
            "minecraft:gold",
            "minecraft:coast",
            "humanoid",
            None,
        )
        .unwrap();
        assert_eq!(t.texture, "minecraft:trims/models/armor/coast_leggings");
        assert_eq!(
            t.palette.as_deref(),
            Some("minecraft:trims/color_palettes/gold")
        );
        // Unknown registry entries draw nothing.
        assert!(
            TrimTexture::resolve(
                &registry(),
                "minecraft:wood",
                "minecraft:coast",
                "humanoid",
                None,
            )
            .is_none()
        );
    }

    #[test]
    fn same_material_armor_uses_the_darker_palette() {
        let resolve = |m| {
            TrimTexture::resolve(
                &registry(),
                "minecraft:iron",
                "minecraft:coast",
                "humanoid",
                Some(m),
            )
            .unwrap()
        };
        assert_eq!(
            resolve("minecraft:iron").palette.as_deref(),
            Some("minecraft:trims/color_palettes/iron_darker")
        );
        assert_eq!(
            resolve("minecraft:gold").palette.as_deref(),
            Some("minecraft:trims/color_palettes/iron")
        );
        assert_eq!(
            resolve("minecraft:diamond").palette.as_deref(),
            Some("minecraft:trims/color_palettes/iron")
        );
    }

    #[test]
    fn vanilla_trims_are_recoloured() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/horizon-client/1.21.1");
        if !root.join("assets/minecraft/textures/trims").is_dir() {
            return;
        }
        let registry = TrimRegistry::load(&root);
        let t = TrimTexture::resolve(
            &registry,
            "minecraft:gold",
            "minecraft:coast",
            "humanoid_leggings",
            None,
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
