//! The eight terrain-router fields used by Java Edition 26.3.
use super::{
    DecodeError, Object, climate::ClimateSampler, density::DensityRegistry, optional, required,
};
use horizon_core::density::{
    DensitySampler,
    graph::{CompileError, DensityCompiler, FunctionId},
};
use std::sync::Arc;

/// Declaration and compilation order: the six climate fields, surface, density.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum RouterField {
    Temperature,
    Vegetation,
    Continents,
    Erosion,
    Depth,
    Ridges,
    ChunkSurfaceLevel,
    FinalDensity,
}
impl RouterField {
    pub const ALL: [Self; 8] = [
        Self::Temperature,
        Self::Vegetation,
        Self::Continents,
        Self::Erosion,
        Self::Depth,
        Self::Ridges,
        Self::ChunkSurfaceLevel,
        Self::FinalDensity,
    ];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Temperature => "temperature",
            Self::Vegetation => "vegetation",
            Self::Continents => "continents",
            Self::Erosion => "erosion",
            Self::Depth => "depth",
            Self::Ridges => "ridges",
            Self::ChunkSurfaceLevel => "chunk_surface_level",
            Self::FinalDensity => "final_density",
        }
    }
}

/// Root IDs belong to the registry graph used to decode this router.
#[derive(Clone, Copy, Debug)]
pub struct NoiseRouter {
    functions: [FunctionId; 8],
    /// `NoiseRouter.initialDensityWithoutJaggedness`, when the settings carry
    /// it: 1.21.8's F3 line samples it for the AS slot. (1.21.11's line uses
    /// the surface field instead, so this stays out of `RouterField::ALL`.)
    initial_density: Option<FunctionId>,
}
impl NoiseRouter {
    /// Decode the router object itself. Noise settings, aquifer and material
    /// configuration are separate codecs and are not parsed by this method.
    /// Missing/null fields or any invalid root leave the registry unchanged.
    /// `chunk_surface_level` falls back to `preliminary_surface_level`:
    /// 1.21.11 names the surface function that way, and 26.x wraps the same
    /// function in an interpolated 16x1 cell (`chunk_surface_level`).
    pub fn from_json(json: &str, registry: &mut DensityRegistry) -> Result<Self, DecodeError> {
        let object: Object = serde_json::from_str(json)?;
        let mut inputs = RouterField::ALL
            .iter()
            .map(|field| -> Result<&str, DecodeError> {
                let raw = if *field == RouterField::ChunkSurfaceLevel {
                    optional(&object, field.name())
                        .or_else(|| optional(&object, "preliminary_surface_level"))
                        .ok_or(DecodeError::Field(field.name()))?
                } else {
                    required(&object, field.name())?
                };
                Ok(raw.get())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let has_initial =
            optional(&object, "initial_density_without_jaggedness").map(|raw| raw.get());
        if let Some(raw) = has_initial {
            inputs.push(raw);
        }
        let mut decoded = registry.decode_functions(&inputs)?;
        let initial_density = if has_initial.is_some() { decoded.pop() } else { None };
        let functions = decoded
            .try_into()
            .map_err(|_| DecodeError::Field("router field count"))?;
        Ok(Self {
            functions,
            initial_density,
        })
    }
    pub fn function(self, field: RouterField) -> FunctionId {
        self.functions[field as usize]
    }
    /// `NoiseRouter.initialDensityWithoutJaggedness`, when the settings carry it.
    pub fn initial_density(self) -> Option<FunctionId> {
        self.initial_density
    }
    /// One compiler owns the cache namespace for every router field. Existing
    /// compiler samplers and cache IDs are reused rather than reset per root.
    pub fn compile(self, compiler: &mut DensityCompiler) -> Result<RouterSamplers, CompileError> {
        let samplers = self
            .functions
            .iter()
            .map(|id| compiler.get_sampler(*id))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .expect("one sampler for each of eight router fields");
        Ok(RouterSamplers { samplers })
    }
    /// Compile only the six climate roots, in vanilla's sampler-binding order.
    pub fn compile_climate(
        self,
        compiler: &mut DensityCompiler,
    ) -> Result<ClimateSampler, CompileError> {
        let samplers = self.functions[..6]
            .iter()
            .map(|id| compiler.get_sampler(*id))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .expect("one sampler for each of six climate fields");
        Ok(ClimateSampler::new(samplers))
    }
}
#[derive(Debug)]
pub struct RouterSamplers {
    samplers: [Arc<dyn DensitySampler>; 8],
}
impl RouterSamplers {
    pub fn get(&self, field: RouterField) -> &Arc<dyn DensitySampler> {
        &self.samplers[field as usize]
    }
    pub fn climate_sampler(&self) -> ClimateSampler {
        ClimateSampler::new(std::array::from_fn(|i| self.samplers[i].clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_core::density::SamplerContext;
    use std::collections::BTreeMap;

    #[test]
    fn roots_share_holder_cache_and_failed_router_leaves_graph_unchanged() {
        let mut registry = DensityRegistry::from_json(
            &BTreeMap::new(),
            &BTreeMap::from([(
                "minecraft:shared".into(),
                r#"{"type":"cache","input":{"type":"gradient","axis":"x","from_coordinate":0,"to_coordinate":16,"from_value":-1,"to_value":1}}"#.into(),
            )]),
        )
        .unwrap();
        let object: BTreeMap<_, _> = RouterField::ALL
            .iter()
            .map(|field| (field.name(), "minecraft:shared"))
            .collect();
        let json = serde_json::to_string(&object).unwrap();
        let expected = registry
            .graph()
            .clone()
            .insert(horizon_core::density::graph::GraphNode::Constant(123.0))
            .unwrap();
        let invalid = json
            .replace(
                "\"temperature\":\"minecraft:shared\"",
                "\"temperature\":123",
            )
            .replace(
                "\"final_density\":\"minecraft:shared\"",
                "\"final_density\":{\"type\":\"missing\"}",
            );
        assert!(NoiseRouter::from_json(&invalid, &mut registry).is_err());
        assert_eq!(registry.decode_functions(&["123"]).unwrap()[0], expected);
        let router = NoiseRouter::from_json(&json, &mut registry).unwrap();
        for field in RouterField::ALL {
            assert_eq!(
                router.function(field),
                registry.reference("minecraft:shared").unwrap()
            );
        }
        let mut compiler = DensityCompiler::new_seeded(registry.into_graph(), 0, false);
        let samplers = router.compile(&mut compiler).unwrap();
        assert_eq!(compiler.cache_count(), 1);
        let mut context = SamplerContext::cached();
        for field in RouterField::ALL {
            assert_eq!(
                samplers
                    .get(field)
                    .sample_value(&mut context, [4, 99, -32])
                    .unwrap(),
                -0.5
            );
        }
    }
}

#[cfg(test)]
mod preliminary_surface_level_test {
    use super::*;
    use horizon_core::density::SamplerContext;
    use std::collections::BTreeMap;
    /// `NoiseRouter` reads 1.21.11's `preliminary_surface_level` as the
    /// surface field when `chunk_surface_level` is absent (the 1.21.11
    /// overworld router has no `chunk_surface_level` key).
    #[test]
    fn preliminary_surface_level_fills_the_surface_field() {
        let mut registry = DensityRegistry::from_json(
            &BTreeMap::new(),
            &BTreeMap::from([(
                "minecraft:shared".into(),
                r#"{"type":"constant","value":3.5}"#.into(),
            )]),
        )
        .unwrap();
        let object: BTreeMap<_, _> = RouterField::ALL
            .iter()
            .map(|field| {
                let name = if *field == RouterField::ChunkSurfaceLevel {
                    "preliminary_surface_level"
                } else {
                    field.name()
                };
                (name, "minecraft:shared")
            })
            .collect();
        let json = serde_json::to_string(&object).unwrap();
        let router = NoiseRouter::from_json(&json, &mut registry).unwrap();
        assert_eq!(
            router.function(RouterField::ChunkSurfaceLevel),
            registry.reference("minecraft:shared").unwrap()
        );
        let mut compiler = DensityCompiler::new_seeded(registry.into_graph(), 0, false);
        let samplers = router.compile(&mut compiler).unwrap();
        let mut context = SamplerContext::cached();
        assert_eq!(
            samplers
                .get(RouterField::ChunkSurfaceLevel)
                .sample_value(&mut context, [4, 99, -32])
                .unwrap(),
            3.5
        );
    }
}
