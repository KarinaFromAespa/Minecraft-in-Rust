//! Biome-selected neighboring carvers and their per-entry legacy seeds.
use super::{CanyonCarver, CarverError, CaveCarver};
use crate::worldgen::{
    DecodeError, Object, anchor::WorldGenerationContext, density::identifier, optional, required,
};
use horizon_core::{
    carving::{CarverOutput, CarvingMask, CarvingMaskError},
    position::ChunkPos,
    random::{LegacyRandom, RandomSource},
};
use std::{collections::BTreeMap, sync::Arc};

/// 1.21.1-era definitions wrap their fields in a `config` object
/// (`{"type": ..., "config": {...}}`); 26.x flattened the config into
/// the definition. Lift the config's fields to the top level, keeping
/// the outer `type` (and any outer field the config does not override).
/// Definitions without a `config` object pass through unchanged.
fn unwrap_legacy_config(json: &str) -> Result<String, DecodeError> {
    let mut value: serde_json::Value = serde_json::from_str(json)?;
    let Some(config) = value.get("config").cloned() else {
        return Ok(json.to_owned());
    };
    let Some(config) = config.as_object() else {
        return Ok(json.to_owned());
    };
    let Some(object) = value.as_object_mut() else {
        return Ok(json.to_owned());
    };
    for (key, field) in config {
        if key != "type" {
            object.insert(key.clone(), field.clone());
        }
    }
    object.remove("config");
    Ok(serde_json::to_string(&value)?)
}

/// One carver entry or a list of them, as raw JSON values.
fn entries_of(
    raw: &serde_json::value::RawValue,
) -> Result<Vec<Box<serde_json::value::RawValue>>, DecodeError> {
    if raw.get().starts_with('[') {
        Ok(serde_json::from_str(raw.get())?)
    } else {
        Ok(vec![serde_json::from_str(raw.get())?])
    }
}

#[derive(Clone, Debug)]
pub enum WorldCarver {
    Cave(CaveCarver),
    Canyon(CanyonCarver),
}
impl WorldCarver {
    pub fn from_json(json: &str) -> Result<Self, DecodeError> {
        let json = unwrap_legacy_config(json)?;
        let object: Object = serde_json::from_str(&json)?;
        match identifier(&serde_json::from_str::<String>(
            required(&object, "type")?.get(),
        )?)?
        .as_str()
        {
            // 1.21.1's nether cave is its own carver type; 26.x folded
            // it into the cave carver (`NetherWorldCarver` extends
            // `CaveWorldCarver` with the same tunnel generation).
            "minecraft:cave" | "minecraft:nether_cave" => {
                Ok(Self::Cave(CaveCarver::from_json(&json)?))
            }
            "minecraft:canyon" => Ok(Self::Canyon(CanyonCarver::from_json(&json)?)),
            _ => Err(DecodeError::Field("world carver type")),
        }
    }
    pub fn is_start_chunk(&self, random: &mut impl RandomSource) -> bool {
        match self {
            Self::Cave(c) => c.is_start_chunk(random),
            Self::Canyon(c) => c.is_start_chunk(random),
        }
    }
    pub fn carve<O: CarverOutput>(
        &self,
        context: WorldGenerationContext,
        random: &mut impl RandomSource,
        target: ChunkPos,
        origin: ChunkPos,
        output: &mut O,
    ) -> Result<bool, CarverError<O::Error>> {
        match self {
            Self::Cave(c) => c.carve(context, random, target, origin, output),
            Self::Canyon(c) => c.carve(context, random, target, origin, output),
        }
    }
}
/// Immutable named carvers. Inline definitions and direct holder lists are
/// supported; tagged sets and live registry reloads remain separate work.
pub struct CarverCatalog {
    definitions: BTreeMap<String, Arc<WorldCarver>>,
}
impl CarverCatalog {
    pub fn from_json(definitions: &BTreeMap<String, String>) -> Result<Self, DecodeError> {
        if definitions.len() > 8192 {
            return Err(DecodeError::Field("carver registry size"));
        }
        let mut result = BTreeMap::new();
        for (name, json) in definitions {
            let name = identifier(name)?;
            if result
                .insert(name, Arc::new(WorldCarver::from_json(json)?))
                .is_some()
            {
                return Err(DecodeError::Field("duplicate carver name"));
            }
        }
        Ok(Self {
            definitions: result,
        })
    }
    /// A biome's carvers: 1.21.1's `BiomeGenerationSettings` keeps them
    /// by `GenerationStep$Carving` (`{"air": [...], "liquid": [...]}`);
    /// 1.21.2 flattened them to a list. A step's value is a list or a
    /// bare name (`"air": "minecraft:nether_cave"`). Only the air step
    /// is carved here: no vanilla 1.21.1 biome defines liquid carvers,
    /// and 26.3 carves air only.
    pub fn decode_set(&self, json: &str) -> Result<Vec<Arc<WorldCarver>>, DecodeError> {
        use serde_json::value::RawValue;
        let raw: Box<RawValue> = serde_json::from_str(json)?;
        let entries: Vec<Box<RawValue>> = if raw.get().starts_with('{') {
            let object: Object = serde_json::from_str(raw.get())?;
            match optional(&object, "air") {
                Some(value) => entries_of(value)?,
                None => Vec::new(),
            }
        } else {
            entries_of(&raw)?
        };
        if entries.len() > 1024 {
            return Err(DecodeError::Field("biome carver count"));
        }
        entries
            .iter()
            .map(|raw| {
                if let Ok(name) = serde_json::from_str::<String>(raw.get()) {
                    let name = identifier(&name)?;
                    self.definitions
                        .get(&name)
                        .cloned()
                        .ok_or_else(|| DecodeError::Registry(format!("unknown carver {name}")))
                } else {
                    Ok(Arc::new(WorldCarver::from_json(raw.get())?))
                }
            })
            .collect()
    }
}
#[derive(Debug)]
pub enum MaskGenerationError<E> {
    Source(E),
    Mask(CarvingMaskError),
    Carver(CarverError<CarvingMaskError>),
    TooManyCarvers,
}
impl<E: std::fmt::Display> std::fmt::Display for MaskGenerationError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(e) => e.fmt(f),
            Self::Mask(e) => e.fmt(f),
            Self::Carver(e) => e.fmt(f),
            Self::TooManyCarvers => f.write_str("biome carver count exceeds 1024"),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for MaskGenerationError<E> {}

/// Build the union mask from a 17×17 origin neighborhood, X then Z. The provider
/// selects each origin's ordered biome carvers using its uncached biome resolver
/// at the origin's minimum quart X/Z and quart Y=0. Repeated entries keep their
/// individual ordinal seeds. The caller applies a successfully returned mask.
pub fn generate_carving_mask<'a, E>(
    world_seed: i64,
    target: ChunkPos,
    context: WorldGenerationContext,
    upgrading: bool,
    mut carvers: impl FnMut(ChunkPos) -> Result<&'a [Arc<WorldCarver>], E>,
) -> Result<CarvingMask, MaskGenerationError<E>> {
    let min = context.min_y.wrapping_add(1);
    let max = context
        .min_y
        .wrapping_add(context.height)
        .wrapping_sub(1)
        .wrapping_sub(if upgrading { 0 } else { 7 });
    let mut mask = CarvingMask::new(min, max).map_err(MaskGenerationError::Mask)?;
    for dx in -8..=8 {
        for dz in -8..=8 {
            let origin = ChunkPos::new(target.x.wrapping_add(dx), target.z.wrapping_add(dz));
            let selected = carvers(origin).map_err(MaskGenerationError::Source)?;
            if selected.len() > 1024 {
                return Err(MaskGenerationError::TooManyCarvers);
            }
            for (index, carver) in selected.iter().enumerate() {
                let mut random =
                    large_feature_random(world_seed.wrapping_add(index as i64), origin);
                if carver.is_start_chunk(&mut random) {
                    carver
                        .carve(context, &mut random, target, origin, &mut mask)
                        .map_err(MaskGenerationError::Carver)?;
                }
            }
        }
    }
    Ok(mask)
}
/// The legacy `WorldgenRandom.setLargeFeatureSeed` stream used by carving.
pub fn large_feature_random(seed: i64, origin: ChunkPos) -> LegacyRandom {
    let mut random = LegacyRandom::new(seed);
    let x = random.next_long();
    let z = random.next_long();
    random
        .set_seed(i64::from(origin.x).wrapping_mul(x) ^ i64::from(origin.z).wrapping_mul(z) ^ seed);
    random
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 1.21.1 configured carvers in their jar form (`type` + `config`),
    /// with the jars' values (compacted: debug settings, lava level and the
    /// replaceable tag are not read by the carvers).
    fn definitions() -> BTreeMap<String, String> {
        BTreeMap::from([
            (
                "minecraft:cave".to_owned(),
                r#"{"type": "minecraft:cave", "config": {
                    "probability": 0.15,
                    "y": {"type": "minecraft:uniform",
                        "min_inclusive": {"above_bottom": 8},
                        "max_inclusive": {"absolute": 180}},
                    "floor_level": {"type": "minecraft:uniform",
                        "min_inclusive": -1.0, "max_exclusive": -0.4},
                    "horizontal_radius_multiplier": {"type": "minecraft:uniform",
                        "min_inclusive": 0.7, "max_exclusive": 1.4},
                    "vertical_radius_multiplier": {"type": "minecraft:uniform",
                        "min_inclusive": 0.8, "max_exclusive": 1.3},
                    "yScale": {"type": "minecraft:uniform",
                        "min_inclusive": 0.1, "max_exclusive": 0.9}
                }}"#
                .to_owned(),
            ),
            (
                "minecraft:nether_cave".to_owned(),
                r#"{"type": "minecraft:nether_cave", "config": {
                    "probability": 0.2,
                    "y": {"type": "minecraft:uniform",
                        "min_inclusive": {"absolute": 0},
                        "max_inclusive": {"below_top": 1}},
                    "floor_level": -0.7,
                    "horizontal_radius_multiplier": 1.0,
                    "vertical_radius_multiplier": 1.0,
                    "yScale": 0.5
                }}"#
                .to_owned(),
            ),
            (
                "minecraft:canyon".to_owned(),
                r#"{"type": "minecraft:canyon", "config": {
                    "probability": 0.01,
                    "y": {"type": "minecraft:uniform",
                        "min_inclusive": {"absolute": 10},
                        "max_inclusive": {"absolute": 67}},
                    "vertical_rotation": {"type": "minecraft:uniform",
                        "min_inclusive": -0.125, "max_exclusive": 0.125},
                    "shape": {
                        "distance_factor": {"type": "minecraft:uniform",
                            "min_inclusive": 0.75, "max_exclusive": 1.0},
                        "horizontal_radius_factor": {"type": "minecraft:uniform",
                            "min_inclusive": 0.75, "max_exclusive": 1.0},
                        "thickness": {"type": "minecraft:trapezoid",
                            "min": 0.0, "max": 6.0, "plateau": 2.0},
                        "vertical_radius_center_factor": 0.0,
                        "vertical_radius_default_factor": 1.0,
                        "width_smoothness": 3
                    },
                    "yScale": 3.0
                }}"#
                .to_owned(),
            ),
        ])
    }

    fn as_cave(carver: &WorldCarver) -> &CaveCarver {
        match carver {
            WorldCarver::Cave(cave) => cave,
            WorldCarver::Canyon(_) => panic!("expected a cave carver"),
        }
    }

    #[test]
    fn hard_coded_cave_defaults_match_1_21_1() {
        let catalog = CarverCatalog::from_json(&definitions()).unwrap();
        let cave_set = catalog.decode_set(r#"["minecraft:cave"]"#).unwrap();
        let cave = as_cave(&cave_set[0]);
        // `CaveWorldCarver.getCaveBound` 15, `getThickness` without the
        // nether doubling, the 1-in-10 thickness multiplier on, `getYScale` 1.
        assert_eq!(cave.count.bounds(), [0, 14]);
        assert_eq!(cave.thickness.bounds(), [0.0, 3.0]);
        assert!(cave.weird_thickness_bias);
        assert_eq!(cave.start_vertical_radius_multiplier.bounds(), [1.0, 1.0]);
        assert_eq!(cave.room_vertical_radius_multiplier.bounds(), [0.1, 0.9]);
        let nether_set = catalog.decode_set(r#"["minecraft:nether_cave"]"#).unwrap();
        let nether = as_cave(&nether_set[0]);
        // `NetherWorldCarver.getCaveBound` 10, `getThickness` doubled, no
        // 1-in-10 multiplier, `getYScale` 5.
        assert_eq!(nether.count.bounds(), [0, 9]);
        assert_eq!(nether.thickness.bounds(), [0.0, 6.0]);
        assert!(!nether.weird_thickness_bias);
        assert_eq!(nether.start_vertical_radius_multiplier.bounds(), [5.0, 5.0]);
        assert_eq!(nether.room_vertical_radius_multiplier.bounds(), [0.5, 0.5]);
    }

    #[test]
    fn canyon_keeps_y_scale_on_the_config() {
        let catalog = CarverCatalog::from_json(&definitions()).unwrap();
        let canyon_set = catalog.decode_set(r#"["minecraft:canyon"]"#).unwrap();
        let canyon = match &*canyon_set[0] {
            WorldCarver::Canyon(canyon) => canyon,
            WorldCarver::Cave(_) => panic!("expected a canyon carver"),
        };
        assert_eq!(canyon.shape.y_scale.bounds(), [3.0, 3.0]);
    }

    #[test]
    fn decode_set_reads_1_21_1_step_carvers() {
        let catalog = CarverCatalog::from_json(&definitions()).unwrap();
        // 1.21.1's plains: the air step as a list.
        let set = catalog
            .decode_set(r#"{"air": ["minecraft:cave", "minecraft:canyon"]}"#)
            .unwrap();
        assert_eq!(set.len(), 2);
        // 1.21.1's nether biomes: the air step as a bare name.
        let set = catalog
            .decode_set(r#"{"air": "minecraft:nether_cave"}"#)
            .unwrap();
        assert_eq!(set.len(), 1);
        assert_eq!(as_cave(&set[0]).thickness.bounds(), [0.0, 6.0]);
        // 1.21.1's End biomes: no carvers at all.
        assert!(catalog.decode_set(r#"{}"#).unwrap().is_empty());
        // A liquid step is not carved: no vanilla 1.21.1 biome defines one.
        assert!(
            catalog
                .decode_set(r#"{"air": [], "liquid": ["minecraft:cave"]}"#)
                .unwrap()
                .is_empty()
        );
        // The flat 1.21.2 list still decodes, as does a bare name.
        assert_eq!(
            catalog.decode_set(r#"["minecraft:cave"]"#).unwrap().len(),
            1
        );
        assert_eq!(catalog.decode_set(r#""minecraft:cave""#).unwrap().len(), 1);
        assert!(
            catalog
                .decode_set(r#"{"air": ["minecraft:missing"]}"#)
                .is_err()
        );
    }
}
