//! Axolotl-specific damage, animation and prey rules; activities live in animal_brain.
use super::{Mob, MobEvent, MobWorld, Species, Who, animal_brain, keyframes::AnimationState};
use horizon_core::random::RandomSource;
pub const PLAY_DEAD_TICKS: i32 = 200;
pub const HUNTING_COOLDOWN: i64 = 2400;
/// `Axolotl.getMaxAirSupply`.
pub const MAX_AIR: i32 = 6000;

/// AxolotlAttackablesSensor: always-hostile targets bypass the hunting cooldown.
pub fn prey_eligible(
    distance: f64,
    water: bool,
    hostile: bool,
    hunt: bool,
    cooldown: bool,
    attackable: bool,
) -> bool {
    distance <= 64.0 && water && (hostile || hunt && !cooldown) && attackable
}
/// Preserve the ordered random draws in `Axolotl.hurt` (1.21.1; renamed
/// `hurtServer` in 1.21.2), even out of water.
fn roll_play_dead(
    random: &mut impl RandomSource,
    no_ai: bool,
    health: f32,
    max: f32,
    damage: f32,
    water: bool,
    entity_source: bool,
    already: bool,
) -> bool {
    !no_ai
        && random.next_int_bound(3).unwrap_or(0) == 0
        && ((random.next_int_bound(3).unwrap_or(0) as f32) < damage || health / max < 0.5)
        && damage < health
        && water
        && entity_source
        && !already
}
pub fn before_damage(m: &mut Mob, damage: f32, source: &super::Damage) {
    if m.species() != Species::Axolotl {
        return;
    }
    let playing = m.extra.axolotl.playing_dead;
    if roll_play_dead(
        &mut m.random,
        m.no_ai,
        m.health,
        m.attrs.max_health,
        damage,
        m.fluids.in_water,
        source.attacker.is_some() || source.is_projectile(),
        playing,
    ) {
        animal_brain::set_play_dead(m);
    }
}
pub fn is_playing_dead(m: &Mob) -> bool {
    m.species() == Species::Axolotl && m.extra.axolotl.playing_dead
}
/// Axolotl.onStopAttacking: help the player whose last damage killed the target.
pub fn on_stop_attacking(m: &Mob, w: &MobWorld, target: Who, events: &mut Vec<MobEvent>) {
    if let Who::Mob(id) = target
        && let Some(s) = w.seen(id)
        && !s.alive
        && s.last_damage
            .is_some_and(|d| d.attacker == Some(Who::Player))
        && w.player.as_ref().is_some_and(|p| {
            m.bounds()
                .inflate(horizon_core::geometry::Vec3::new(20.0, 20.0, 20.0))
                .intersects(p.bounds)
        })
    {
        events.push(MobEvent::AxolotlSupportPlayer { mob: m.id });
    }
}
/// `AxolotlModel.setupAnim` (1.21.1): the model lerps each part's rotation
/// 5% per render frame toward the pose the axolotl's state selects
/// (`Mth.rotLerp`), and 1.21.1 has no `BinaryAnimator`, no easing function
/// and no `AnimationState` enum — all three arrived in 1.21.2. The port
/// keeps the four blend weights the model reads and moves each one toward
/// its discrete target once per game tick by the three frame-lerps a tick
/// holds at 60 fps (`1 - 0.95^3`), so the weights settle on the same ~1 s
/// time constant as vanilla's per-frame lerp. The seven exclusive baby
/// animation states are a 26.3 carry-over with no 1.21.1 counterpart —
/// babies use this same model — and are flagged for the body_anim follow-up.
#[derive(Clone, Debug, Default)]
pub struct Animation {
    pub playing_dead: bool,
    old: [f32; 4],
    value: [f32; 4],
    pub states: [AnimationState; 7],
}
/// One game tick's worth of the model's per-frame 5% lerp (three frames).
const LERP_PER_TICK: f32 = 1.0 - 0.95f32 * 0.95 * 0.95;
impl Animation {
    pub fn tick(&mut self, baby: bool, water: bool, ground: bool, moving: bool, age: f32) {
        self.old = self.value;
        // `AxolotlModel.setupAnim`'s exclusive selection: playing dead wins,
        // else water (swim/hover by `moving`), else ground (crawl/lay), else
        // air holds no pose at all. 1.21.2's `tickAnimations` selects the
        // same four states with `isInWaterOrBubble`; the port's `water` is
        // `fluids.in_water` — a bubble column reads as air here (flagged).
        let targets = [
            self.playing_dead,
            !self.playing_dead && water,
            !self.playing_dead && !water && ground,
            moving,
        ];
        for (v, on) in self.value.iter_mut().zip(targets) {
            let target = if on { 1.0 } else { 0.0 };
            *v += (target - *v) * LERP_PER_TICK;
        }
        if baby {
            let selected = if self.playing_dead {
                6
            } else if moving {
                if water && !ground {
                    1
                } else if !water && ground {
                    0
                } else {
                    2
                }
            } else if water && !ground {
                4
            } else if water && ground {
                5
            } else {
                3
            };
            for (i, state) in self.states.iter_mut().enumerate() {
                if i == selected {
                    state.start_if_stopped(age);
                } else {
                    state.stop();
                }
            }
        }
    }
    /// The weight for one pose, interpolated between the last two ticks.
    /// 1.21.1 applies no easing: the model's own 5% lerp is the smoothing.
    pub fn factor(&self, i: usize, partial: f32) -> f32 {
        (self.old[i] + (self.value[i] - self.old[i]) * partial).clamp(0.0, 1.0)
    }
}
/// The per-tick analogue of `AxolotlModel.setupAnim`'s per-frame lerp: the
/// `moving` predicate is `WalkAnimationState.isMoving` (`limb_speed` over
/// 1e-5) or a head/body turn, as in 1.21.2's `tickAnimations`.
pub fn tick_animation(m: &mut Mob) {
    if m.species() != Species::Axolotl {
        return;
    }
    let moving =
        m.limb_speed > 1.0e-5 || m.yaw != m.previous_yaw || m.head_pitch != m.previous_head_pitch;
    let baby = m.is_baby();
    m.extra
        .axolotl
        .tick(baby, m.fluids.in_water, m.on_ground, moving, m.age as f32);
}
#[cfg(test)]
mod axolotl_parity_tests {
    use super::*;
    use horizon_core::random::LegacyRandom;
    #[test]
    fn prey_water_range_and_cooldown_match_native() {
        assert!(prey_eligible(64.0, true, false, true, false, true));
        assert!(!prey_eligible(64.01, true, false, true, false, true));
        assert!(!prey_eligible(4.0, false, true, true, false, true));
        assert!(!prey_eligible(4.0, true, false, true, true, true));
        assert!(prey_eligible(4.0, true, true, false, true, true));
        assert!(!prey_eligible(4.0, true, false, false, false, true));
        assert!(!prey_eligible(4.0, true, true, true, false, false));
    }
    #[test]
    fn damage_roll_matches_native_draw_order_and_gates() {
        for seed in 0..100 {
            for (water, entity, already, no_ai) in [
                (true, true, false, false),
                (false, true, false, false),
                (true, false, false, false),
                (true, true, true, false),
                (true, true, false, true),
            ] {
                let mut expected = LegacyRandom::new(seed);
                let mut actual = LegacyRandom::new(seed);
                let result = !no_ai
                    && expected.next_int_bound(3).unwrap() == 0
                    && ((expected.next_int_bound(3).unwrap() as f32) < 2.0 || 4.0f32 / 14.0 < 0.5)
                    && 2.0 < 4.0
                    && water
                    && entity
                    && !already;
                assert_eq!(
                    roll_play_dead(&mut actual, no_ai, 4.0, 14.0, 2.0, water, entity, already),
                    result
                );
                assert_eq!(actual.next_int(), expected.next_int());
            }
        }
    }
    #[test]
    fn playing_dead_lerps_and_selects_exclusive_baby_pose() {
        // 1.21.1's model lerps 5% per frame; one game tick holds three
        // frames at 60 fps, so after k ticks a weight is 1 - 0.95^(3k) of
        // the way to its target (closed form, f64, never the code under
        // test). No sine easing: after one tick the weight is exactly the
        // per-tick step, not the 1.21.2 easeInOutSine value (~0.0245).
        let after = |k: i32| 1.0f64 - 0.95f64.powi(3 * k);
        let close = |a: f32, b: f64| (f64::from(a) - b).abs() < 1e-6;
        let mut x = Animation {
            playing_dead: true,
            ..Animation::default()
        };
        for _ in 0..10 {
            x.tick(true, true, true, true, 20.0);
        }
        assert!(close(x.factor(0, 1.0), after(10)));
        assert!(close(x.factor(3, 1.0), after(10)));
        assert_eq!(x.factor(1, 1.0), 0.0);
        assert_eq!(x.factor(2, 1.0), 0.0);
        assert!(x.states.iter().filter(|s| s.started.is_some()).count() == 1);
        assert!(x.states[6].started.is_some());
        // The partial-tick interpolation hands the last tick's value over:
        // at partial 0 the weight is the previous tick's, at 1 the new one.
        let before = x.factor(0, 1.0);
        x.tick(true, true, true, true, 21.0);
        assert_eq!(x.factor(0, 0.0), before);
        assert!(x.factor(0, 0.5) > before && x.factor(0, 0.5) < x.factor(0, 1.0));
        x.playing_dead = false;
        for _ in 0..10 {
            x.tick(true, true, false, true, 30.0);
        }
        assert!(close(x.factor(1, 1.0), after(10)));
        // Eleven rise ticks, not ten: the partial-tick check above ran one
        // more tick with playing_dead still set before the decay phase.
        assert!(close(x.factor(0, 1.0), after(11) * 0.95f64.powi(30)));
        assert!(x.states[1].started.is_some());
    }
    #[test]
    fn air_holds_no_pose_and_channels_decay() {
        // `setupAnim` in air calls no pose function, so every weight's
        // target is 0 and they decay to the default pose.
        let mut x = Animation::default();
        for _ in 0..100 {
            x.tick(false, true, false, true, 20.0);
        }
        assert!(x.factor(1, 1.0) > 0.999);
        for _ in 0..100 {
            x.tick(false, false, false, false, 30.0);
        }
        for i in 0..4 {
            assert!(x.factor(i, 1.0) < 1e-4, "channel {i} did not decay");
        }
    }
}
