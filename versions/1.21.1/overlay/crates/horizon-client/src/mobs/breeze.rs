//! Breezes (`Breeze`): the poses and their animations, the long jump's
//! arithmetic, the sounds of `Breeze.tick` and `BreezeModel`'s layers. The
//! brain (`BreezeAi` and its behaviours) is in `monster_brain`.
use super::{
    Damage, Mob, MobEvent, MobWorld, Species, Who,
    anim::{Poses, State},
    keyframes::Animation,
};
use horizon_core::{
    geometry::{Aabb, Vec3},
    jmath,
    random::RandomSource,
};
use std::collections::HashMap;

// `variant3` is the pose, `variant` the pose the animations last saw,
// `vector[2]` `soundTick`. AnimState states: idle, shoot, slide, slide back,
// inhale, long jump.
pub const STANDING: u8 = 0;
pub const SHOOTING: u8 = 1;
pub const INHALING: u8 = 2;
pub const LONG_JUMPING: u8 = 3;
pub const SLIDING: u8 = 4;

const ALLOWED_ANGLES: [i32; 5] = [40, 55, 60, 75, 80];

/// `Breeze`'s constructor: no goals, the brain thinks (`monster_brain`).
pub fn register(m: &mut Mob) {
    m.set_malus(super::path::PathType::DangerTrapdoor, -1.0);
    m.set_malus(super::path::PathType::DamageFire, -1.0);
}
/// `Breeze.isInvulnerableTo`: another breeze (or itself).
pub fn accepts_damage(m: &Mob, source: &Damage) -> bool {
    !(source.attacker == Some(Who::Mob(m.id)) || source.attacker_species == Some(Species::Breeze))
}
pub fn pose(m: &Mob) -> u8 {
    m.extra.variant3
}
pub(super) fn set_pose(m: &mut Mob, pose: u8) {
    m.extra.variant3 = pose;
}
/// `Pose.id` of the pose (`sync::pose_id`), and its inverse.
pub fn pose_id(m: &Mob) -> u8 {
    match pose(m) {
        SHOOTING => 16,
        INHALING => 17,
        LONG_JUMPING => 6,
        SLIDING => 15,
        _ => 0,
    }
}
pub(super) fn set_pose_id(m: &mut Mob, id: u8) {
    set_pose(
        m,
        match id {
            16 => SHOOTING,
            17 => INHALING,
            6 => LONG_JUMPING,
            15 => SLIDING,
            _ => STANDING,
        },
    );
}
/// `Breeze.getSnoutYPosition`: the eye height less 0.4. The wind charge a
/// breeze shoots starts here (`BreezeWindCharge(Breeze, Level)` puts it at
/// the breeze's x, snout Y and z). 1.21.2 renamed this `getFiringYPosition`
/// and moved it to the middle of the box plus 0.3, which is not 1.21.1.
pub fn snout_y(m: &Mob) -> f64 {
    m.eye_y() - 0.4
}
/// `Entity.getY(0.5)`: the height `Shoot.tick` aims its charge from in
/// 1.21.1 — the target's `getY` less this, not the snout.
pub fn shoot_aim_y(m: &Mob) -> f64 {
    m.position.y + f64::from(m.height()) / 2.0
}
/// `LongJump.canJumpFromCurrentPosition`: four blocks of air or water above.
/// (1.21.2 also refuses a breeze standing on honey; 1.21.1 does not check
/// the block under it.)
pub(super) fn can_jump_from_here(m: &Mob, w: &MobWorld) -> bool {
    let (x, y, z) = (
        m.position.x.floor() as i32,
        m.position.y.floor() as i32,
        m.position.z.floor() as i32,
    );
    (1..=4).all(|i| {
        w.facts.is_air(w.world.block(x, y + i, z))
            || w.fluid(x, y + i, z) == crate::blocks::Fluid::Water
    })
}
/// `LongJump.snapToSurface`: the block above where a clip ten blocks down
/// hits, else ten blocks up.
pub(super) fn snap_to_surface(w: &MobWorld, p: Vec3) -> Option<[i32; 3]> {
    let above = |hit: Vec3| {
        [
            hit.x.floor() as i32,
            hit.y.floor() as i32 + 1,
            hit.z.floor() as i32,
        ]
    };
    if let Some(hit) = w.clip_block(p, Vec3::new(p.x, p.y - 10.0, p.z)) {
        return Some(above(hit));
    }
    w.clip_block(p, Vec3::new(p.x, p.y + 10.0, p.z)).map(above)
}
/// `EntityType.isBlockDangerous` for the breeze (not fire immune).
pub(super) fn dangerous_block(name: &str) -> bool {
    matches!(
        name,
        "minecraft:fire"
            | "minecraft:soul_fire"
            | "minecraft:lava"
            | "minecraft:magma_block"
            | "minecraft:lava_cauldron"
            | "minecraft:wither_rose"
            | "minecraft:sweet_berry_bush"
            | "minecraft:cactus"
            | "minecraft:powder_snow"
    )
}
/// `LongJumpUtil.calculateJumpVectorForAngle`; with a world, the arc is
/// checked for collisions (`checkCollision`).
pub(super) fn jump_vector(
    m: &Mob,
    target: Vec3,
    max_velocity: f32,
    angle: i32,
    collide: Option<&MobWorld>,
) -> Option<Vec3> {
    let pos = m.position;
    let plane = Vec3::new(target.x - pos.x, 0.0, target.z - pos.z)
        .normalize()
        .scale(0.5);
    let aim = target.subtract(plane);
    let d = aim.subtract(pos);
    let angrad = angle as f32 * std::f32::consts::PI / 180.0;
    // Math.atan2 is StrictMath.atan2 (fdlibm).
    let xz = horizon_core::geometry::trig::fdlibm_atan2(d.z, d.x);
    let r2 = d.x * d.x + 0.0 + d.z * d.z;
    let r = r2.sqrt();
    let y = d.y;
    let g = m.gravity();
    let sin2 = jmath::sin(f64::from(2.0 * angrad));
    let cos_sq = jmath::pow(jmath::cos(f64::from(angrad)), 2.0);
    let (sin, cos) = (jmath::sin(f64::from(angrad)), jmath::cos(f64::from(angrad)));
    let v0sq = r2 * g / (r * sin2 - 2.0 * y * cos_sq);
    if v0sq < 0.0 {
        return None;
    }
    let v0 = v0sq.sqrt();
    if v0 > f64::from(max_velocity) {
        return None;
    }
    let (v0r, v0y) = (v0 * cos, v0 * sin);
    if let Some(w) = collide {
        // `ceil(r / v0r) * 2` points along the arc, each step clear of blocks.
        let samples = (r / v0r).ceil() as i32 * 2;
        let (sin_xz, cos_xz) = (jmath::sin(xz), jmath::cos(xz));
        let mut ri = 0.0;
        let mut previous: Option<Vec3> = None;
        for _ in 0..samples - 1 {
            ri += r / f64::from(samples);
            let yi = sin / cos * ri - jmath::pow(ri, 2.0) * g / (2.0 * v0sq * jmath::pow(cos, 2.0));
            let p = Vec3::new(pos.x + ri * cos_xz, pos.y + yi, pos.z + ri * sin_xz);
            if previous.is_some_and(|q| !clear_transition(m, w, q, p)) {
                return None;
            }
            previous = Some(p);
        }
    }
    Some(Vec3::new(v0r * jmath::cos(xz), v0y, v0r * jmath::sin(xz)).scale(f64::from(0.95_f32)))
}
/// `LongJumpUtil.isClearTransition`: the box of `Pose.LONG_JUMPING` fits at
/// points no further apart than nine tenths of its smaller side.
fn clear_transition(m: &Mob, w: &MobWorld, from: Vec3, to: Vec3) -> bool {
    let (width, height, _) = m.awake_dims_in(true);
    let (width, height) = (width as f32, height as f32);
    let d = to.subtract(from);
    let min = f64::from(width.min(height));
    let checks = (d.length() / min).ceil() as i32;
    let step = d.normalize().scale(min * f64::from(0.9_f32));
    let half = f64::from(width) / 2.0;
    let mut p = from;
    (0..checks).all(|i| {
        p = if i == checks - 1 {
            to
        } else {
            p.add_vector(step)
        };
        // `EntityDimensions.makeBoundingBox`.
        w.no_collision(Aabb::new(
            Vec3::new(p.x - half, p.y, p.z - half),
            Vec3::new(p.x + half, p.y + f64::from(height), p.z + half),
        ))
    })
}
/// `LongJump.calculateOptimalJumpVector`: the allowed angles shuffled, the
/// first that reaches the target, at the fixed maximum velocity of 1.4.
/// (1.21.2 scales the maximum by the follow range and adds a jump-boost
/// lift; 1.21.1 does neither.)
pub(super) fn optimal_jump_vector(m: &mut Mob, target: Vec3) -> Option<Vec3> {
    let mut angles = ALLOWED_ANGLES;
    for i in (2..=angles.len()).rev() {
        let j = m.random.next_int_bound(i as i32).unwrap_or(0) as usize;
        angles.swap(i - 1, j);
    }
    angles
        .iter()
        .find_map(|&a| jump_vector(m, target, 1.4_f32, a, None))
}
/// Whether `Breeze.shouldDiscardFriction` applies (a long jump in the air).
pub fn discards_friction(m: &Mob) -> bool {
    m.species() == Species::Breeze && pose(m) == LONG_JUMPING
}
/// `Breeze.tick` before `super.tick()`: the ground particles the pose asks
/// for, then the whirl sound clock (`playWhirlSound` is a local sound, heard on
/// the client only). The long jump draws its own trail instead of crumbs,
/// and any other pose resets the trail first.
pub fn tick(m: &mut Mob, w: &MobWorld, events: &mut Vec<MobEvent>) {
    match pose(m) {
        SLIDING => {
            if let Some(count) = ground_particle_count(m) {
                emit_ground_particles(m, w, count, events);
            }
        }
        LONG_JUMPING => emit_jump_trail_particles(m, w, events),
        SHOOTING | INHALING | STANDING => {
            // `resetJumpTrail`, then the crumbs.
            m.extra.jump_trail_started_tick = 0;
            if let Some(count) = ground_particle_count(m) {
                emit_ground_particles(m, w, count, events);
            }
        }
        _ => {}
    }
    whirl(m, events);
}
/// `Breeze.emitJumpTrailParticles`: for the first five ticks of a long jump,
/// three crumbs of the block the breeze is in (else the one it stands on) at
/// its position plus its movement plus a tenth of a block up. There is no
/// render-shape check here, unlike the ground crumbs.
pub fn emit_jump_trail_particles(m: &mut Mob, w: &MobWorld, events: &mut Vec<MobEvent>) {
    m.extra.jump_trail_started_tick += 1;
    if m.extra.jump_trail_started_tick > 5 {
        return;
    }
    let p = m.position;
    // `getInBlockState`, else `getBlockStateOn`, as in `emitGroundParticles`.
    let cell = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
    let in_block = w.world.block(cell[0], cell[1], cell[2]);
    let state = if w.facts.is_air(in_block) {
        let on = m.block_on_legacy(w);
        w.world.block(on[0], on[1], on[2])
    } else {
        in_block
    };
    let v = m.velocity;
    events.push(MobEvent::LandingDust {
        state,
        // `position().add(getDeltaMovement()).add(0, 0.1, 0)`.
        at: [p.x + v.x, p.y + v.y + 0.1, p.z + v.z],
        count: 3,
        // `addParticle(..., 0.0, 0.0, 0.0)`: no speed to the crumbs.
        speed: 0.0,
    });
}
/// `Breeze.tick`'s sound clock: `soundTick` counts down from a random 1 to 80
/// and `playWhirlSound` (a local sound) plays when it reaches 0.
fn whirl(m: &mut Mob, events: &mut Vec<MobEvent>) {
    if m.extra.vector[2] == 0.0 {
        m.extra.vector[2] = f64::from(m.random.next_int_between_inclusive(1, 80).unwrap_or(1));
    } else {
        m.extra.vector[2] -= 1.0;
    }
    if m.extra.vector[2] == 0.0 {
        let pitch = 0.7 + 0.4 * m.random.next_float();
        let volume = 0.8 + 0.2 * m.random.next_float();
        // An entity-bound sound instance plays only while its entity isn't silent.
        if !m.silent {
            events.push(MobEvent::LocalSound(
                "entity.breeze.whirl",
                [m.position.x, m.position.y, m.position.z],
                volume,
                pitch,
            ));
        }
    }
}
/// The crumbs `Breeze.tick`'s pose arm asks `emitGroundParticles` for:
/// shooting, inhaling and standing `1 + random.nextInt(1)`, sliding twenty, and
/// none for the long jump (which draws its own trail). The draw is made even
/// when there is no block to crumble, so it is part of the tick's random.
pub fn ground_particle_count(m: &mut Mob) -> Option<u32> {
    match pose(m) {
        SHOOTING | INHALING | STANDING => Some(1 + m.random.next_int_bound(1).unwrap_or(0) as u32),
        SLIDING => Some(20),
        _ => None,
    }
}
/// `Breeze.emitGroundParticles(count)`: `count` crumbs of the block the breeze
/// stands in (else the one it stands on), drawn at rest at the centre of its
/// box and the height of its feet.
pub fn emit_ground_particles(m: &Mob, w: &MobWorld, count: u32, events: &mut Vec<MobEvent>) {
    if m.extra.passenger {
        return;
    }
    let p = m.position;
    // `getInBlockState`, else `getBlockStateOn`.
    let cell = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
    let in_block = w.world.block(cell[0], cell[1], cell[2]);
    let state = if w.facts.is_air(in_block) {
        let on = m.block_on_legacy(w);
        w.world.block(on[0], on[1], on[2])
    } else {
        in_block
    };
    if w.facts.get(state).render_shape == crate::blocks::RenderShape::Invisible {
        return;
    }
    events.push(MobEvent::LandingDust {
        state,
        // `getBoundingBox().getCenter()` on x and z, `position().y` for it.
        at: [p.x, p.y, p.z],
        count: count as i32,
        // `addParticle(..., 0.0, 0.0, 0.0)`: no speed to the crumbs.
        speed: 0.0,
    });
}
/// The client's pose-driven animation states (`onSyncedDataUpdated` and
/// `Breeze.tick`).
pub fn ai_step(m: &mut Mob) {
    let age = m.age as f32;
    let current = pose(m);
    if current != m.extra.variant {
        // `resetAnimations`, then the pose's own animation
        // (`onSyncedDataUpdated`): shooting starts the shoot, the long jump
        // starts the jump, sliding starts the slide. Inhaling starts nothing
        // in 1.21.1 — the inhale state is only started from 1.21.2 on — and
        // standing starts no idle either: `Breeze.tick` starts no animation
        // state in 1.21.1.
        let st = &mut m.anim.states;
        st[1].stop();
        st[0].stop();
        st[4].stop();
        st[5].stop();
        match current {
            SHOOTING => st[1].start_if_stopped(age),
            LONG_JUMPING => st[5].start_if_stopped(age),
            SLIDING => st[2].start_if_stopped(age),
            _ => {}
        }
        m.extra.variant = current;
    }
    if current != SLIDING && m.anim.states[2].started.is_some() {
        m.anim.states[3].start(age);
        m.anim.states[2].stop();
    }
}
/// The sounds a client of a server makes for a breeze itself, since a
/// server's `playLocalSound` does nothing: `Breeze.tick`'s whirl, then
/// `Mob.baseTick`'s ambient clock and `Breeze.playAmbientSound`.
pub fn client_sounds(m: &mut Mob, events: &mut Vec<MobEvent>) {
    whirl(m, events);
    if m.alive() {
        let roll = m.random.next_int_bound(1000).unwrap_or(999);
        let t = m.ambient_timer;
        m.ambient_timer += 1;
        if roll < t {
            m.ambient_timer = -m.ambient_interval();
            if let Some(s) = ambient(m)
                && !m.silent
            {
                let at = [m.position.x, m.position.y, m.position.z];
                events.push(MobEvent::LocalSound(s, at, 1.0, 1.0));
            }
        }
    }
}
/// `Breeze.playAmbientSound` (a local sound at volume and pitch 1) and its
/// sound selection.
pub fn ambient(m: &Mob) -> Option<&'static str> {
    if m.ai.target.is_some() && m.on_ground {
        return None;
    }
    Some(if m.on_ground {
        "entity.breeze.idle_ground"
    } else {
        "entity.breeze.idle_air"
    })
}
/// `BreezeModel.setupAnim`: the wind's spin (the three wind parts circle,
/// the head bobs, the rods turn), then the four keyframe animations 1.21.1
/// applies — shoot, slide, slide back and the jump. The idle and inhale
/// keyframes are in the loop too, but their states are never started in
/// 1.21.1 (`millis` is `None` for them), so they apply nothing; 1.21.2
/// starts them.
pub fn anim(m: &Mob, s: &State, p: &mut Poses, animations: &HashMap<String, Animation>) {
    let age = s.age;
    // `setupAnim`'s spin: `angle = ageInTicks * PI * -0.1`, on the parts at
    // rest (the model is reset before this runs).
    let angle = f64::from(age) * std::f64::consts::PI * -0.1;
    let (sin, cos) = (angle.sin(), angle.cos());
    let wind_top = p.get("wind_top");
    wind_top[0] = (cos * 1.0 * 0.6) as f32;
    wind_top[2] = (sin * 1.0 * 0.6) as f32;
    let wind_mid = p.get("wind_mid");
    wind_mid[0] = (sin * 0.5 * 0.8) as f32;
    wind_mid[2] = (cos * 0.8) as f32;
    let wind_bottom = p.get("wind_bottom");
    wind_bottom[0] = (cos * -0.25 * 1.0) as f32;
    wind_bottom[2] = (sin * -0.25 * 1.0) as f32;
    p.get("head")[1] = 4.0 + (cos / 4.0) as f32;
    p.yrot("rods", age * std::f32::consts::PI * 0.1);
    for (state, name) in [
        (&m.anim.states[0], "IDLE"),
        (&m.anim.states[1], "SHOOT"),
        (&m.anim.states[2], "SLIDE"),
        (&m.anim.states[3], "SLIDE_BACK"),
        (&m.anim.states[4], "INHALE"),
        (&m.anim.states[5], "JUMP"),
    ] {
        if let (Some(ms), Some(a)) = (
            state.millis(age),
            animations.get(&format!("BreezeAnimation.{name}")),
        ) {
            a.apply(ms, 1.0, p);
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn the_highest_arc_reaches_a_target_within_range() {
        // Angle 80 degrees: v0^2 = r^2 g / (r sin 2a - 2 y cos^2 a).
        let g = 0.08;
        let (r, y): (f64, f64) = (10.0, 0.0);
        let a = 60.0_f64.to_radians();
        let v0sq = r * r * g / (r * (2.0 * a).sin() - 2.0 * y * a.cos().powi(2));
        assert!(v0sq.sqrt() < 1.4);
    }
}
#[cfg(test)]
mod ground_particle_tests {
    use super::*;
    use crate::mobs::sensor_scan_tests::kind;

    fn breeze(at: Vec3) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(1, kind, at, 0.0)
    }

    /// `Breeze.tick`'s pose arm: sliding asks for twenty crumbs and makes no
    /// draw, shooting, inhaling and standing ask for `1 + nextInt(1)` and make
    /// one, and the long jump asks for none.
    #[test]
    fn the_pose_asks_for_its_crumb_count_and_draws_once_or_never() {
        // The mob's random, advanced the way the pose's arm does it.
        let advance = |m: &Mob, draw: bool| {
            let mut probe = m.random.clone();
            if draw {
                let _ = probe.next_int_bound(1);
            }
            probe.next_int_bound(1_000_000).unwrap_or(0)
        };
        for (pose, count, draw) in [
            (SLIDING, 20, false),
            (STANDING, 1, true),
            (SHOOTING, 1, true),
            (INHALING, 1, true),
        ] {
            let mut m = breeze(Vec3::new(0.5, 64.0, 0.5));
            set_pose(&mut m, pose);
            let want = advance(&m, draw);
            assert_eq!(ground_particle_count(&mut m), Some(count), "pose {pose}");
            assert_eq!(
                m.random.next_int_bound(1_000_000).unwrap_or(0),
                want,
                "pose {pose}: {} draw(s)",
                u8::from(draw)
            );
        }
        // The long jump takes the trail arm: no count and no draw.
        let mut m = breeze(Vec3::new(0.5, 64.0, 0.5));
        set_pose(&mut m, LONG_JUMPING);
        let want = advance(&m, false);
        assert_eq!(ground_particle_count(&mut m), None);
        assert_eq!(m.random.next_int_bound(1_000_000).unwrap_or(0), want);
    }

    /// `Breeze.emitGroundParticles`: one `BlockParticleOption(BLOCK, state)` at
    /// a time, at rest, at the centre of the breeze's box and the height of its
    /// feet, of the block it stands in or else the one it stands on; none as a
    /// passenger or over a block that draws nothing (air).
    #[test]
    fn a_breeze_crumbles_the_block_under_its_feet() {
        use crate::mobs::world::with_built_test_world;
        let ran = with_built_test_world(
            &[],
            |world, registry| {
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                let stone = registry.default_state("minecraft:stone").unwrap();
                for x in 0..16 {
                    for z in 0..16 {
                        world.set(x, 63, z, stone).unwrap();
                    }
                }
            },
            |w, _| {
                let stone = w.registry.default_state("minecraft:stone").unwrap();
                let dust = |m: &Mob| {
                    let mut events = Vec::new();
                    emit_ground_particles(m, w, 1, &mut events);
                    events
                        .into_iter()
                        .map(|e| match e {
                            MobEvent::LandingDust {
                                state,
                                at,
                                count,
                                speed,
                            } => (state, at, count, speed),
                            other => panic!("not block crumbs: {other:?}"),
                        })
                        .collect::<Vec<_>>()
                };
                // Feet at 64.0 over stone at y = 63: the block it stands on.
                let on_stone = breeze(Vec3::new(4.5, 64.0, 2.5));
                let crumbs = dust(&on_stone);
                assert_eq!(crumbs.len(), 1, "one event of crumbs, {crumbs:?}");
                let (state, at, count, speed) = crumbs[0];
                assert_eq!(state, stone);
                // `getBoundingBox().getCenter()` on x and z, `position().y`.
                assert_eq!(at, [4.5, 64.0, 2.5]);
                assert_eq!(count, 1);
                assert_eq!(speed, 0.0, "`addParticle(..., 0, 0, 0)`: at rest");
                // Twenty a tick while sliding, all at that one spot.
                let mut sliding = breeze(Vec3::new(4.5, 64.0, 2.5));
                set_pose(&mut sliding, SLIDING);
                let mut events = Vec::new();
                let count = ground_particle_count(&mut sliding).unwrap();
                emit_ground_particles(&sliding, w, count, &mut events);
                assert!(
                    matches!(
                        events.as_slice(),
                        [MobEvent::LandingDust {
                            state: s,
                            at: [4.5, 64.0, 2.5],
                            count: 20,
                            speed: 0.0,
                        }] if *s == stone
                    ),
                    "{events:?}"
                );
                // A passenger crumbles nothing.
                let mut riding = breeze(Vec3::new(4.5, 64.0, 2.5));
                riding.extra.passenger = true;
                assert!(dust(&riding).is_empty());
                // Over air the state is air, whose render shape draws nothing.
                let flying = breeze(Vec3::new(4.5, 100.0, 2.5));
                assert!(dust(&flying).is_empty());
            },
        );
        // Without the vanilla data under .local/horizon-client there is no world
        // to crumble: the test has nothing to check.
        let _ = ran;
    }
}

#[cfg(test)]
mod invulnerability_tests {
    use super::*;
    use crate::mobs::{DamageKind, sensor_scan_tests::kind};

    fn test_breeze(id: u32) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(id, kind, Vec3::ZERO, 0.0)
    }

    /// Scenario 1: Default/legacy behavior preserved:
    /// Breeze takes normal damage from player, generic damage, fall damage.
    #[test]
    fn breeze_takes_normal_damage_from_player_fall_and_generic() {
        let mut b = test_breeze(1);
        let initial_health = b.health;
        assert!(initial_health > 0.0);

        // Player attack
        let player_hit = Damage::player([0.0, 0.0, 0.0]);
        assert!(
            b.damage(2.0, player_hit),
            "player attack should hurt breeze"
        );
        assert_eq!(b.health, initial_health - 2.0);

        // Fall damage
        b.invulnerable = 0;
        let health_before_fall = b.health;
        assert!(
            b.damage(3.0, Damage::fall()),
            "fall damage should hurt breeze"
        );
        assert_eq!(b.health, health_before_fall - 3.0);

        // Generic damage
        b.invulnerable = 0;
        let health_before_generic = b.health;
        assert!(
            b.damage(1.0, Damage::of(DamageKind::Generic)),
            "generic damage should hurt breeze"
        );
        assert_eq!(b.health, health_before_generic - 1.0);
    }

    /// Scenario 2: Blocking/rejection of disallowed actions:
    /// Breeze rejects damage when attacker is another Breeze (`source.attacker_species == Some(Species::Breeze)`),
    /// returning `false` from `m.damage(...)` and taking no damage.
    #[test]
    fn breeze_rejects_damage_from_another_breeze() {
        let mut b = test_breeze(1);
        let initial_health = b.health;

        // Direct mob attack from another breeze
        let other_breeze_mob = Damage::mob(2, [0.0, 0.0, 0.0]).with_species(Species::Breeze);
        assert!(
            !b.damage(5.0, other_breeze_mob),
            "breeze should reject damage from another breeze"
        );
        assert_eq!(b.health, initial_health, "health must not change");

        // Thrown wind charge or projectile from another breeze
        let other_breeze_proj = Damage {
            kind: DamageKind::Thrown,
            attacker: Some(Who::Mob(2)),
            from: Some([1.0, 0.0, 0.0]),
            attacker_species: Some(Species::Breeze),
        };
        assert!(
            !b.damage(3.0, other_breeze_proj),
            "breeze should reject projectile damage from another breeze"
        );
        assert_eq!(b.health, initial_health, "health must remain intact");

        // Directly verify breeze::accepts_damage
        assert!(!accepts_damage(&b, &other_breeze_mob));
        assert!(!accepts_damage(&b, &other_breeze_proj));
    }

    /// Scenario 3: Successful execution when requirements are met:
    /// Breeze accepts damage from other mob species (e.g. Zombie, Skeleton) when `source.attacker_species` is Zombie/Skeleton.
    #[test]
    fn breeze_accepts_damage_from_other_mob_species() {
        let mut b = test_breeze(1);
        let initial_health = b.health;

        // Attack from Zombie
        let zombie_hit = Damage::mob(5, [0.0, 0.0, 0.0]).with_species(Species::Zombie);
        assert!(
            accepts_damage(&b, &zombie_hit),
            "breeze accepts damage from zombie"
        );
        assert!(
            b.damage(4.0, zombie_hit),
            "breeze must take damage from zombie"
        );
        assert_eq!(b.health, initial_health - 4.0);

        // Attack from Skeleton
        b.invulnerable = 0;
        let skeleton_hit = Damage::mob(6, [0.0, 0.0, 0.0]).with_species(Species::Skeleton);
        assert!(
            accepts_damage(&b, &skeleton_hit),
            "breeze accepts damage from skeleton"
        );
        assert!(
            b.damage(2.0, skeleton_hit),
            "breeze must take damage from skeleton"
        );
        assert_eq!(b.health, initial_health - 6.0);
    }

    /// Scenario 4: Special / edge cases:
    /// Breeze rejects self-inflicted damage (`source.attacker == Some(Who::Mob(m.id))`),
    /// and verify bypasses_invulnerability behavior if applicable.
    #[test]
    fn breeze_rejects_self_damage_and_respects_invulnerability_flags() {
        let mut b = test_breeze(1);
        let initial_health = b.health;

        // Self-inflicted damage with no species tag
        let self_hit_no_species = Damage::mob(b.id, [0.0, 0.0, 0.0]);
        assert!(
            !accepts_damage(&b, &self_hit_no_species),
            "breeze rejects self-hit even without species"
        );
        assert!(
            !b.damage(5.0, self_hit_no_species),
            "breeze takes no damage from itself"
        );
        assert_eq!(b.health, initial_health);

        // Self-inflicted damage with species tag
        let self_hit_with_species =
            Damage::mob(b.id, [0.0, 0.0, 0.0]).with_species(Species::Breeze);
        assert!(
            !accepts_damage(&b, &self_hit_with_species),
            "breeze rejects self-hit with species"
        );
        assert!(
            !b.damage(5.0, self_hit_with_species),
            "breeze takes no damage from itself"
        );
        assert_eq!(b.health, initial_health);

        // Invulnerable flag on Mob:
        b.invulnerable_flag = true;
        // Normal damage does not bypass invulnerability flag
        let normal_player = Damage::player([0.0, 0.0, 0.0]);
        assert!(
            !b.damage(5.0, normal_player),
            "invulnerable_flag blocks normal player damage"
        );
        assert_eq!(b.health, initial_health);

        // GenericKill bypasses invulnerability flag
        let kill_damage = Damage::of(DamageKind::GenericKill);
        assert!(kill_damage.kind.bypasses_invulnerability());
        assert!(
            b.damage(1.0, kill_damage),
            "GenericKill bypasses invulnerability flag"
        );
        assert_eq!(b.health, initial_health - 1.0);

        // But another Breeze with GenericKill is still rejected by Breeze.isInvulnerableTo
        b.invulnerable = 0;
        let breeze_kill = Damage::of(DamageKind::GenericKill).with_species(Species::Breeze);
        assert!(
            !accepts_damage(&b, &breeze_kill),
            "Breeze.isInvulnerableTo rejects breeze attacker even for GenericKill"
        );
        assert!(
            !b.damage(1.0, breeze_kill),
            "breeze takes no damage from breeze GenericKill"
        );
    }
}

#[cfg(test)]
mod snout_tests {
    use super::*;
    use crate::mobs::sensor_scan_tests::kind;

    fn breeze(at: Vec3) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(1, kind, at, 0.0)
    }

    /// `Breeze.getSnoutYPosition` is the eye height less 0.4, and
    /// `Shoot.tick` aims from `getY(0.5)`: the charge starts at the snout
    /// and is aimed from the middle of the box, and neither is 1.21.2's
    /// firing height (the middle of the box plus 0.3).
    #[test]
    fn the_charge_starts_at_the_snout_and_aims_from_half_height() {
        let m = breeze(Vec3::new(0.5, 64.0, 0.5));
        assert_eq!(snout_y(&m), m.eye_y() - 0.4);
        assert_eq!(shoot_aim_y(&m), m.position.y + f64::from(m.height()) / 2.0);
        // The 1.21.2 firing height is a third, different value.
        assert_ne!(snout_y(&m), shoot_aim_y(&m) + 0.3);
    }
}

#[cfg(test)]
mod optimal_jump_tests {
    use super::*;
    use crate::mobs::sensor_scan_tests::kind;

    fn breeze(at: Vec3) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(1, kind, at, 0.0)
    }

    /// `LongJump.calculateOptimalJumpVector` caps the velocity at the fixed
    /// 1.4, not at the follow range scaled: a target ten blocks away needs
    /// about 0.88, which a follow range of 12 would cap at 0.7 in 1.21.2
    /// and fail, while a target thirty away needs about 1.55, which a
    /// follow range of 100 would cap at 5.8 in 1.21.2 and reach.
    #[test]
    fn the_maximum_jump_velocity_is_a_fixed_one_point_four() {
        // v0^2 = r^2 g / (r sin 2a - 2 y cos^2 a), y = 0, g = 0.08; the
        // aim point sits half a block short of the target.
        let v0 = |r: f64, a_deg: f64| {
            let a = a_deg.to_radians();
            (r * r * 0.08 / (r * (2.0 * a).sin())).sqrt()
        };
        assert!((0.7..1.4).contains(&v0(9.5, 40.0)));
        assert!((1.4..5.84).contains(&v0(29.5, 40.0)));
        let mut near = breeze(Vec3::new(0.5, 64.0, 0.5));
        near.attrs.follow_range = 12.0;
        assert!(optimal_jump_vector(&mut near, Vec3::new(10.5, 64.0, 0.5)).is_some());
        let mut far = breeze(Vec3::new(0.5, 64.0, 0.5));
        far.attrs.follow_range = 100.0;
        assert!(optimal_jump_vector(&mut far, Vec3::new(30.5, 64.0, 0.5)).is_none());
    }

    /// A jump boost does not lift the breeze's long jump in 1.21.1: the
    /// vector is the same with the effect as without (1.21.2 adds the
    /// boost to the jump's y). Both mobs share id and position, so their
    /// randoms shuffle the angles identically.
    #[test]
    fn jump_boost_does_not_lift_the_long_jump() {
        let mut plain = breeze(Vec3::new(0.5, 64.0, 0.5));
        let mut boosted = breeze(Vec3::new(0.5, 64.0, 0.5));
        boosted.extra.effects.push(("minecraft:jump_boost", 100, 0));
        assert!(boosted.has_effect("minecraft:jump_boost"));
        let target = Vec3::new(10.5, 64.0, 0.5);
        assert_eq!(
            optimal_jump_vector(&mut plain, target),
            optimal_jump_vector(&mut boosted, target)
        );
    }
}

#[cfg(test)]
mod honey_tests {
    use super::*;
    use crate::mobs::sensor_scan_tests::kind;
    use crate::mobs::world::with_built_test_world;

    fn breeze(at: Vec3) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(1, kind, at, 0.0)
    }

    /// `LongJump.canJumpFromCurrentPosition` does not refuse honey in
    /// 1.21.1: a breeze inside a honey block, with four blocks of air
    /// above, can jump (1.21.2 refuses while its own block is honey).
    #[test]
    fn a_breeze_inside_honey_can_still_jump() {
        let ran = with_built_test_world(
            &[],
            |world, registry| {
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                let honey = registry.default_state("minecraft:honey_block").unwrap();
                world.set(0, 63, 0, honey).unwrap();
            },
            |w, _| {
                let m = breeze(Vec3::new(0.5, 63.5, 0.5));
                assert!(can_jump_from_here(&m, w));
            },
        );
        let _ = ran;
    }
}

#[cfg(test)]
mod animation_tests {
    use super::*;
    use crate::mobs::Part;
    use crate::mobs::sensor_scan_tests::kind;

    fn breeze(at: Vec3) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(1, kind, at, 0.0)
    }

    /// `Breeze.onSyncedDataUpdated` in 1.21.1 starts the shoot on shooting,
    /// the jump on long jumping and the slide on sliding — and nothing on
    /// inhaling or standing: the inhale and idle states are never started.
    #[test]
    fn only_shooting_jumping_and_sliding_start_an_animation() {
        for (pose, started) in [(SHOOTING, 1), (LONG_JUMPING, 5), (SLIDING, 2)] {
            let mut m = breeze(Vec3::new(0.5, 64.0, 0.5));
            set_pose(&mut m, pose);
            ai_step(&mut m);
            assert!(m.anim.states[started].started.is_some(), "pose {pose}");
        }
        for pose in [INHALING, STANDING] {
            let mut m = breeze(Vec3::new(0.5, 64.0, 0.5));
            set_pose(&mut m, pose);
            ai_step(&mut m);
            assert!(
                m.anim.states.iter().all(|s| s.started.is_none()),
                "pose {pose}: no animation starts"
            );
        }
    }

    /// Leaving the slide starts the slide back and stops the slide.
    #[test]
    fn leaving_the_slide_starts_the_slide_back() {
        let mut m = breeze(Vec3::new(0.5, 64.0, 0.5));
        set_pose(&mut m, SLIDING);
        ai_step(&mut m);
        assert!(m.anim.states[2].started.is_some());
        set_pose(&mut m, STANDING);
        ai_step(&mut m);
        assert!(m.anim.states[2].started.is_none());
        assert!(m.anim.states[3].started.is_some());
    }

    /// `BreezeModel.setupAnim`'s spin: at age 10 the angle is -PI, so the
    /// wind parts sit at their cosine extremes, the head bobs down by a
    /// quarter, and the rods have turned half a revolution. The head's
    /// rest pose is y 0 here, so the 4.0 in the result is the absolute set,
    /// not the rest pose.
    #[test]
    fn the_wind_spins_the_head_bobs_and_the_rods_turn() {
        let part = |name: &str| Part {
            name: name.to_string(),
            pose: [0.0; 9],
            polygons: Vec::new(),
            children: Vec::new(),
        };
        let model = Part {
            name: "root".to_string(),
            pose: [0.0; 9],
            polygons: Vec::new(),
            children: vec![
                part("wind_top"),
                part("wind_mid"),
                part("wind_bottom"),
                part("head"),
                part("rods"),
            ],
        };
        let m = breeze(Vec3::new(0.5, 64.0, 0.5));
        let mut p = Poses::new(&model);
        let s = State {
            pos: 0.0,
            speed: 0.0,
            age: 10.0,
            y_rot: 0.0,
            x_rot: 0.0,
            swing: 0.0,
            baby: false,
            partial: 0.0,
        };
        anim(&m, &s, &mut p, &HashMap::new());
        let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
        let top = p.get("wind_top");
        assert!(
            close(top[0], -0.6) && close(top[2], 0.0),
            "wind_top {top:?}"
        );
        let mid = p.get("wind_mid");
        assert!(
            close(mid[0], 0.0) && close(mid[2], -0.8),
            "wind_mid {mid:?}"
        );
        let bottom = p.get("wind_bottom");
        assert!(
            close(bottom[0], 0.25) && close(bottom[2], 0.0),
            "wind_bottom {bottom:?}"
        );
        assert!(close(p.get("head")[1], 3.75), "head {:?}", p.get("head"));
        assert!(
            close(p.get("rods")[4], std::f32::consts::PI),
            "rods {:?}",
            p.get("rods")
        );
    }
}

#[cfg(test)]
mod trail_tests {
    use super::*;
    use crate::mobs::sensor_scan_tests::kind;
    use crate::mobs::world::with_built_test_world;

    fn breeze(at: Vec3) -> Mob {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:breeze".into();
        k.species = Species::Breeze;
        Mob::new(1, kind, at, 0.0)
    }

    fn dusts(
        events: Vec<MobEvent>,
    ) -> Vec<(horizon_world::registry::BlockStateId, [f64; 3], i32, f64)> {
        events
            .into_iter()
            .filter_map(|e| match e {
                MobEvent::LandingDust {
                    state,
                    at,
                    count,
                    speed,
                } => Some((state, at, count, speed)),
                _ => None,
            })
            .collect()
    }

    /// `Breeze.tick`'s long jump draws three crumbs a tick at the breeze's
    /// position plus its movement plus a tenth up, for five ticks, then
    /// none — and standing resets the trail so the next long jump trails
    /// again.
    #[test]
    fn the_long_jump_trails_crumbs_for_five_ticks() {
        let ran = with_built_test_world(
            &[],
            |world, registry| {
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                let stone = registry.default_state("minecraft:stone").unwrap();
                for x in 0..16 {
                    for z in 0..16 {
                        world.set(x, 63, z, stone).unwrap();
                    }
                }
            },
            |w, _| {
                let stone = w.registry.default_state("minecraft:stone").unwrap();
                let mut m = breeze(Vec3::new(4.5, 64.0, 2.5));
                m.velocity = Vec3::new(0.5, 0.3, -0.2);
                m.extra.vector[2] = 40.0;
                set_pose(&mut m, LONG_JUMPING);
                for tick_no in 1..=6 {
                    let mut events = Vec::new();
                    tick(&mut m, w, &mut events);
                    let found = dusts(events);
                    if tick_no <= 5 {
                        assert_eq!(found.len(), 1, "tick {tick_no}: one trail draw");
                        let (state, at, count, speed) = found[0];
                        assert_eq!(state, stone, "tick {tick_no}: the stone crumbs");
                        assert_eq!(count, 3, "tick {tick_no}: three crumbs");
                        assert_eq!(speed, 0.0, "tick {tick_no}: no speed");
                        // `position + deltaMovement + (0, 0.1, 0)`.
                        assert!((at[0] - 5.0).abs() < 1e-9, "tick {tick_no}: x {at:?}");
                        assert!((at[1] - 64.4).abs() < 1e-9, "tick {tick_no}: y {at:?}");
                        assert!((at[2] - 2.3).abs() < 1e-9, "tick {tick_no}: z {at:?}");
                    } else {
                        assert!(found.is_empty(), "tick {tick_no}: the trail is over");
                    }
                }
                // Standing resets the trail: the next long jump trails again.
                set_pose(&mut m, STANDING);
                let mut events = Vec::new();
                tick(&mut m, w, &mut events);
                set_pose(&mut m, LONG_JUMPING);
                let mut events = Vec::new();
                tick(&mut m, w, &mut events);
                assert!(
                    dusts(events).iter().any(|d| d.2 == 3),
                    "the trail restarts after standing"
                );
            },
        );
        let _ = ran;
    }
}
