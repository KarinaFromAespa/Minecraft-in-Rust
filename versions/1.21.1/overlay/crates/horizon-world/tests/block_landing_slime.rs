//! `SlimeBlock.fallOn` (1.21.1): a bounce-suppressing entity takes the whole
//! fall, a bouncing one takes none.
//!
//! Vanilla 1.21.1 calls `Block.fallOn` (`causeFallDamage` with multiplier
//! 1.0) when `Entity.isSuppressingBounce()`; 1.21.2 drops that super call, so
//! a sneaking entity takes no fall damage on slime at all. The registry here
//! is synthetic (air + slime), so the test needs no prepared resources.

use horizon_core::{
    geometry::{Aabb, Vec3, VoxelShape},
    position::BlockPos,
};
use horizon_world::{
    DATA_VERSION,
    block_entity_push::BlockPushWorld,
    block_landing::{
        BlockLandingRegistry, BlockLandingWorld, DamageSourceOwner, FallDefinition, LandingDamage,
        LandingDefinition, LandingEntityKind, LandingEvent, LandingSound,
    },
    entity_obstruction::EntityIdentity,
    movement_properties::MovementProperties,
    nbt::Tag,
    registry::{BlockRegistry, BlockStateId},
};
use std::collections::BTreeMap;

fn tags() -> (Tag, Tag) {
    let states = Tag::List(vec![
        Tag::String("minecraft:air".into()),
        Tag::String("minecraft:slime_block".into()),
    ]);
    let registry = Tag::compound([
        ("DataVersion", Tag::Int(DATA_VERSION)),
        ("states", states.clone()),
        (
            "defaults",
            Tag::compound([
                ("minecraft:air", Tag::Int(0)),
                ("minecraft:slime_block", Tag::Int(1)),
            ]),
        ),
    ]);
    let coefficients = |reduction: f32| {
        Tag::compound([
            ("friction", Tag::Float(0.8f32.to_bits())),
            ("speedFactor", Tag::Float(1f32.to_bits())),
            ("jumpFactor", Tag::Float(1f32.to_bits())),
            ("bounceRestitution", Tag::Float(0f32.to_bits())),
            ("fallDistanceReduction", Tag::Float(reduction.to_bits())),
            ("fenceGate", Tag::Byte(0)),
        ])
    };
    let movement = Tag::compound([
        ("DataVersion", Tag::Int(DATA_VERSION)),
        ("states", states),
        (
            "blocks",
            Tag::compound([
                // A probe value, not vanilla's: it tells the super call
                // (the whole distance, unscaled) apart from the default
                // rule's fall-through (the distance scaled by 1 - reduction).
                ("minecraft:air", coefficients(0.0)),
                ("minecraft:slime_block", coefficients(0.5)),
            ]),
        ),
    ]);
    (registry, movement)
}

fn landing() -> BlockLandingRegistry {
    let (registry_tag, movement_tag) = tags();
    let registry = BlockRegistry::from_nbt(&registry_tag).unwrap();
    let properties = MovementProperties::from_nbt(&movement_tag, &registry).unwrap();
    let definitions = BTreeMap::from([
        (
            "minecraft:air".to_string(),
            LandingDefinition {
                fall: FallDefinition::Default,
                shelf_mushroom_bounce: false,
            },
        ),
        (
            "minecraft:slime_block".to_string(),
            LandingDefinition {
                fall: FallDefinition::Slime,
                shelf_mushroom_bounce: false,
            },
        ),
    ]);
    BlockLandingRegistry::new(&properties, &definitions).unwrap()
}

/// A `BlockLandingWorld` that records every `causeFallDamage` call.
struct Fake {
    suppressing: bool,
    calls: Vec<(f64, f32, DamageSourceOwner, LandingDamage)>,
}

impl BlockPushWorld for Fake {
    type Error = String;

    fn collision_shape(
        &mut self,
        _state: BlockStateId,
        _position: BlockPos,
    ) -> Result<VoxelShape, String> {
        VoxelShape::from_cube([1, 1, 1], &[true]).map_err(|e| e.to_string())
    }

    fn entities(&mut self, _bounds: Aabb) -> Result<Vec<EntityIdentity>, String> {
        Ok(vec![])
    }

    fn entity_bounds(&self, _entity: EntityIdentity) -> Aabb {
        Aabb::new(Vec3::ZERO, Vec3::ZERO)
    }

    fn teleport_relative(
        &mut self,
        _entity: EntityIdentity,
        _movement: Vec3,
    ) -> Result<(), String> {
        Ok(())
    }
}

impl BlockLandingWorld for Fake {
    type DamageSource = (DamageSourceOwner, LandingDamage);
    type Sound = LandingSound;

    fn is_server_level(&self) -> bool {
        true
    }

    fn is_client_side(&mut self) -> Result<bool, String> {
        Ok(false)
    }

    fn random_float(&mut self) -> Result<f32, String> {
        Ok(0.0)
    }

    fn random_int(&mut self, _bound: i32) -> Result<i32, String> {
        Ok(0)
    }

    fn under_spawn_protection(&mut self, _position: BlockPos) -> Result<bool, String> {
        Ok(false)
    }

    fn mob_griefing(&mut self) -> Result<bool, String> {
        Ok(true)
    }

    fn entity_dimensions(&self) -> (f32, f32) {
        (0.6, 1.8)
    }

    fn suppressing_bounce(&mut self) -> Result<bool, String> {
        Ok(self.suppressing)
    }

    fn damage_source(
        &mut self,
        owner: DamageSourceOwner,
        kind: LandingDamage,
    ) -> Result<Self::DamageSource, String> {
        Ok((owner, kind))
    }

    fn cause_fall_damage(
        &mut self,
        distance: f64,
        multiplier: f32,
        source: Self::DamageSource,
    ) -> Result<bool, String> {
        self.calls.push((distance, multiplier, source.0, source.1));
        Ok(true)
    }

    fn known_sound(&self, sound: LandingSound) -> Self::Sound {
        sound
    }

    fn living_fall_sound(&mut self, _big: bool) -> Result<Self::Sound, String> {
        Ok(LandingSound::HoneyFall)
    }

    fn entity_sound(
        &mut self,
        _sound: Self::Sound,
        _volume: f32,
        _pitch: f32,
    ) -> Result<(), String> {
        Ok(())
    }

    fn block_sound(
        &mut self,
        _position: BlockPos,
        _sound: Self::Sound,
        _volume: f32,
        _pitch: f32,
    ) -> Result<(), String> {
        Ok(())
    }

    fn broadcast_entity_event(&mut self, _event: u8) -> Result<(), String> {
        Ok(())
    }

    fn destroy_block(&mut self, _position: BlockPos, _drops: bool) -> Result<bool, String> {
        Ok(true)
    }

    fn set_block(
        &mut self,
        _position: BlockPos,
        _state: BlockStateId,
        _flags: u32,
    ) -> Result<bool, String> {
        Ok(true)
    }

    fn block_event(
        &mut self,
        _event: LandingEvent,
        _position: BlockPos,
        _state: BlockStateId,
        _with_entity: bool,
    ) -> Result<(), String> {
        Ok(())
    }

    fn level_event(&mut self, _event: i32, _position: BlockPos, _data: i32) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_sneaking_entity_falling_on_slime_takes_the_whole_fall() {
    let landing = landing();
    let mut world = Fake {
        suppressing: true,
        calls: vec![],
    };
    landing
        .fall_on(
            &mut world,
            BlockStateId(1),
            BlockPos::new(0, 64, 0),
            LandingEntityKind::Player,
            8.0,
        )
        .unwrap();
    assert_eq!(
        world.calls,
        vec![(8.0, 1.0, DamageSourceOwner::Entity, LandingDamage::Fall)],
        "1.21.1 falls through to Block.fallOn: the whole 8-block fall at \
         multiplier 1.0, unscaled by the slime's fall-distance reduction"
    );
}

#[test]
fn a_bouncing_entity_falling_on_slime_takes_no_fall_damage() {
    let landing = landing();
    let mut world = Fake {
        suppressing: false,
        calls: vec![],
    };
    landing
        .fall_on(
            &mut world,
            BlockStateId(1),
            BlockPos::new(0, 64, 0),
            LandingEntityKind::Player,
            8.0,
        )
        .unwrap();
    assert_eq!(
        world.calls,
        vec![(8.0, 0.0, DamageSourceOwner::Level, LandingDamage::Fall)],
        "a bounce still calls causeFallDamage, with multiplier 0.0"
    );
}

#[test]
fn a_fall_on_a_plain_block_still_uses_the_default_rule() {
    let landing = landing();
    let mut world = Fake {
        suppressing: true,
        calls: vec![],
    };
    landing
        .fall_on(
            &mut world,
            BlockStateId(0),
            BlockPos::new(0, 64, 0),
            LandingEntityKind::Player,
            8.0,
        )
        .unwrap();
    assert_eq!(
        world.calls,
        vec![(8.0, 1.0, DamageSourceOwner::Entity, LandingDamage::Fall)],
        "the default rule falls through to the unscaled fall at multiplier 1.0"
    );
}
