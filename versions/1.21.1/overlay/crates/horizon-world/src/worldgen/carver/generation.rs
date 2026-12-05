//! Biome-selected neighboring carvers and their per-entry legacy seeds.
use super::{CanyonCarver, CarverError, CaveCarver};
use crate::worldgen::{
    DecodeError, Object, anchor::WorldGenerationContext, density::identifier, required,
};
use horizon_core::{
    carving::{CarverOutput, CarvingMask, CarvingMaskError},
    position::ChunkPos,
    random::{LegacyRandom, RandomSource},
};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug)]
pub enum WorldCarver {
    Cave(CaveCarver),
    Canyon(CanyonCarver),
}
impl WorldCarver {
    pub fn from_json(json: &str) -> Result<Self, DecodeError> {
        let object: Object = serde_json::from_str(json)?;
        match identifier(&serde_json::from_str::<String>(
            required(&object, "type")?.get(),
        )?)?
        .as_str()
        {
            "minecraft:cave" => Ok(Self::Cave(CaveCarver::from_json(json)?)),
            "minecraft:canyon" => Ok(Self::Canyon(CanyonCarver::from_json(json)?)),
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
    pub fn decode_set(&self, json: &str) -> Result<Vec<Arc<WorldCarver>>, DecodeError> {
        use serde_json::value::RawValue;
        let raw: Box<RawValue> = serde_json::from_str(json)?;
        let entries: Vec<Box<RawValue>> = if raw.get().starts_with('[') {
            serde_json::from_str(raw.get())?
        } else if raw.get().starts_with('{') {
            // 1.21.1's biomes select carvers by step: {"air": [...], "liquid": [...]}.
            // 1.21.1's ChunkGenerator.generateCarvers passes only AIR at the CARVERS
            // status, and no vanilla 1.21.1 biome defines a liquid carver, so only
            // the "air" entry is decoded; {} (or a missing "air") selects none.
            let object: serde_json::Value = serde_json::from_str(raw.get())?;
            match object.get("air") {
                None => Vec::new(),
                Some(air) => {
                    let text = serde_json::to_string(air)?;
                    if text.starts_with('[') {
                        serde_json::from_str(&text)?
                    } else {
                        vec![serde_json::from_str::<Box<RawValue>>(&text)?]
                    }
                }
            }
        } else {
            vec![raw]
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
    use std::collections::BTreeMap;

    const CAVE_JSON: &str = r#"{
        "type": "minecraft:cave",
        "probability": 0.02,
        "y": {
            "type": "minecraft:uniform",
            "min_inclusive": {"absolute": -56},
            "max_inclusive": {"absolute": 10}
        },
        "count": 1,
        "thickness": 1.0,
        "floor_level": 0.0,
        "room_vertical_radius_multiplier": 1.0,
        "horizontal_radius_multiplier": 1.0,
        "vertical_radius_multiplier": 1.0
    }"#;

    fn catalog() -> CarverCatalog {
        let mut definitions = BTreeMap::new();
        definitions.insert("minecraft:cave".to_owned(), CAVE_JSON.to_owned());
        CarverCatalog::from_json(&definitions).expect("test carver catalog")
    }

    #[test]
    fn decode_set_accepts_the_1_21_1_step_object_form() {
        let catalog = catalog();
        // 1.21.1's biomes carry {"air": [...]}, never a flat list.
        let air = catalog
            .decode_set(r#"{"air": ["minecraft:cave"]}"#)
            .expect("air carvers decode");
        assert_eq!(air.len(), 1);
        assert!(matches!(air[0].as_ref(), WorldCarver::Cave(_)));
        // An empty object selects no carvers (six vanilla 1.21.1 biomes).
        assert!(
            catalog
                .decode_set("{}")
                .expect("empty carver set decodes")
                .is_empty()
        );
        // The "liquid" entry is never applied at the CARVERS status in 1.21.1:
        // it is ignored, not looked up (no canyon is registered here, so
        // decoding it would fail with an unknown carver).
        let air_only = catalog
            .decode_set(r#"{"air": ["minecraft:cave"], "liquid": ["minecraft:canyon"]}"#)
            .expect("liquid carvers are ignored");
        assert_eq!(air_only.len(), 1);
        assert!(matches!(air_only[0].as_ref(), WorldCarver::Cave(_)));
    }

    #[test]
    fn decode_set_still_accepts_the_flat_list_and_single_name_forms() {
        let catalog = catalog();
        let list = catalog
            .decode_set(r#"["minecraft:cave"]"#)
            .expect("flat carver list decodes");
        assert_eq!(list.len(), 1);
        assert!(matches!(list[0].as_ref(), WorldCarver::Cave(_)));
        let single = catalog
            .decode_set(r#""minecraft:cave""#)
            .expect("single carver name decodes");
        assert_eq!(single.len(), 1);
        assert!(matches!(single[0].as_ref(), WorldCarver::Cave(_)));
    }
}
