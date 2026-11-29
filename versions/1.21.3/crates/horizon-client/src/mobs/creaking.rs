//! Creakings (`Creaking`): they freeze while any player looks at them, wake
//! up when one looks from within 12 blocks, then hunt the nearest visible
//! player and hit every 40 ticks (the brain, `CreakingAi`, is in
//! `monster_brain`). One bound to a creaking heart takes no damage (it only
//! sways and calls the heart, which answers with trails), is removed when
//! the heart no longer protects it and falls apart with the heart.
use super::{
    Damage, Mob, MobEvent, MobWorld, Species, Who,
    anim::{Poses, State},
    keyframes::Animation,
    monster_brain,
};
use crate::containers::BlockEntity;
use horizon_core::geometry::Vec3;
use std::collections::HashMap;

/// `Extra.ints` slots.
const INVULNERABLE: usize = 0;
const ATTACKING: usize = 1;
/// `Extra.counter` bits: hurt while protected, and by a player.
const HURT: i32 = 1;
const HURT_BY_PLAYER: i32 = 2;

/// `Creaking.ACTIVATION_RANGE_SQ`.
const ACTIVATION_RANGE_SQ: f64 = 144.0;
/// The invulnerability flash's length, and the attack animation's: 1.21.3's
/// `doHurtTarget` sets the attack ticks with a literal 20 (1.21.4's named
/// `ATTACK_ANIMATION_DURATION` is 15).
const INVULNERABILITY_TICKS: i32 = 8;
const ATTACK_TICKS: i32 = 20;

/// `Creaking`'s constructor: no goals (the brain thinks), a navigation that
/// floats and never passes doors (`CreakingTransient`'s path navigation sets
/// no `canPassDoors`; 1.21.4's does).
pub fn register(m: &mut Mob) {
    m.ai.nav.can_float = true;
    m.ai.nav.can_pass_doors = false;
}
/// Bound to a heart (`getHomePos() != null`).
pub fn heart_bound(m: &Mob) -> bool {
    is_creaking(m) && m.extra.home.is_some()
}
/// `Creaking.canMove`: false while a player looks at it.
pub fn can_move(m: &Mob) -> bool {
    !m.extra.flag2
}
/// `Creaking.isActive`.
pub fn is_active(m: &Mob) -> bool {
    m.extra.flag
}
/// `Creaking.setTransient` (`CreakingTransient.bindToCreakingHeart`): bind
/// to the heart at `pos`. 1.21.3 sets only the home (1.21.4's `setTransient`
/// also sets pathfinding maluses).
pub fn set_transient(m: &mut Mob, pos: [i32; 3]) {
    m.extra.home = Some(pos);
}
/// The eyes layer shows while the creaking is active (`CreakingModel`'s head
/// parts read `isActive`; 1.21.4's read `eyesGlowing`).
pub fn eyes_glowing(m: &Mob) -> bool {
    is_active(m)
}
/// `Creaking.tearDown`: crumbles away.
pub fn tear_down(m: &mut Mob, events: &mut Vec<MobEvent>) {
    let b = m.bounds();
    let (lo, hi) = (b.min_position(), b.max_position());
    events.push(MobEvent::CreakingTearDown {
        center: [
            (lo.x + hi.x) / 2.0,
            (lo.y + hi.y) / 2.0,
            (lo.z + hi.z) / 2.0,
        ],
        spread: [
            (hi.x - lo.x) * 0.3,
            (hi.y - lo.y) * 0.3,
            (hi.z - lo.z) * 0.3,
        ],
    });
    m.voice("entity.creaking.death", events);
    m.removed = true;
}
/// `CreakingTransient.hurtServer` for a heart-bound creaking: no damage,
/// only the invulnerability animation and the heart's reaction. Returns
/// whether the normal damage path should run. There is no direct-entity or
/// blame gate, and no fire gate (1.21.4's `blameSourceForDamage` check and
/// `isHeartBound` fire immunity are 1.21.4-only); a dead or invulnerable
/// creaking is refused upstream, in `Mob::refuses_damage`.
pub fn accepts_damage(m: &mut Mob, source: &Damage) -> bool {
    if !heart_bound(m) || source.kind.bypasses_invulnerability() {
        return true;
    }
    if m.extra.ints[INVULNERABLE] > 0 {
        return false;
    }
    let by_player = source.attacker == Some(Who::Player);
    m.extra.ints[INVULNERABLE] = INVULNERABILITY_TICKS;
    m.extra.counter |= HURT | if by_player { HURT_BY_PLAYER } else { 0 };
    false
}
/// The rest of `Creaking.hurtServer` for a heart-bound creaking, run by the
/// host right after the damage: whether its heart still protects it, and
/// whether a player is to blame (the heart then calls `creakingHurt`). The
/// caller plays [`sway`] after the heart's reaction.
pub fn take_hurt(m: &mut Mob, w: &MobWorld) -> Option<([i32; 3], bool)> {
    if m.extra.counter & HURT == 0 {
        return None;
    }
    let by_player = m.extra.counter & HURT_BY_PLAYER != 0;
    m.extra.counter &= !(HURT | HURT_BY_PLAYER);
    let home = m.extra.home?;
    protected(m, w).then_some((home, by_player))
}
/// `Mob.playHurtSound` of a heart-bound creaking: the ambient sound clock
/// restarts and it sways.
pub fn sway(m: &mut Mob, events: &mut Vec<MobEvent>) {
    m.ambient_timer = -m.kind.ambient_interval;
    m.voice("entity.creaking.sway", events);
}
/// `Creaking.doHurtTarget`: the attack animation (the sound is the
/// `playAttackSound` that ends `Mob.doHurtTarget`).
pub fn on_attack(m: &mut Mob, events: &mut Vec<MobEvent>) {
    m.extra.ints[ATTACKING] = ATTACK_TICKS;
    broadcast(m, 4, events);
}
/// `Level.broadcastEntityEvent` for a creaking (guests run `entity_event`).
fn broadcast(m: &Mob, event: i8, events: &mut Vec<MobEvent>) {
    events.push(MobEvent::EntityEvent {
        mob: m.id,
        event,
        at: [m.position.x, m.position.y, m.position.z],
    });
}
/// `Creaking.handleEntityEvent` on a client: 66 the invulnerability flash,
/// 4 the attack swing (the sounds are the server's).
pub fn entity_event(m: &mut Mob, event: u8) {
    match event {
        66 => m.extra.ints[INVULNERABLE] = INVULNERABILITY_TICKS,
        4 => m.extra.ints[ATTACKING] = ATTACK_TICKS,
        _ => {}
    }
}
/// The heart this creaking is bound to protects it (`isProtector`); a link
/// read from a save is trusted until the heart resolves it.
fn protected(m: &Mob, w: &MobWorld) -> bool {
    let Some(home) = m.extra.home else {
        return true;
    };
    match w.world.block_entities.get(&(home[0], home[1], home[2])) {
        Some(BlockEntity::CreakingHeart(h)) => match h.creaking {
            Some((Some(id), _)) => id == m.id,
            Some((None, _)) => true,
            None => false,
        },
        _ => false,
    }
}
/// `Creaking.tick` and the start of `aiStep`: protection, timers, freezing.
pub fn update(m: &mut Mob, w: &MobWorld, events: &mut Vec<MobEvent>) {
    // `CreakingTransient.tick`: without its heart's protection it is removed
    // at once (`setRemoved(DISCARDED)`), not left to die.
    if heart_bound(m) && m.alive() && !protected(m, w) {
        m.removed = true;
    }
    // hurtServer set the invulnerability clock since the last tick: entity
    // event 66. (Neither version's `hurtServer` posts a game event here.)
    if m.extra.ints[INVULNERABLE] == INVULNERABILITY_TICKS {
        broadcast(m, 66, events);
    }
    animate(m);
    if m.extra.counter & HURT != 0 {
        // hurtServer: sway, and the heart reacts to a player's hit.
        if protected(m, w) {
            let by_player = m.extra.counter & HURT_BY_PLAYER != 0;
            if let Some(home) = m.extra.home {
                events.push(MobEvent::CreakingHurt {
                    home,
                    by_player,
                    id: m.id,
                });
            }
            sway(m, events);
        }
        m.extra.counter &= !(HURT | HURT_BY_PLAYER);
    }
    if !m.alive() {
        return;
    }
    let now = check_can_move(m, w, events);
    if now != can_move(m) {
        // Creaking.aiStep: ENTITY_ACTION, then the sound.
        entity_action(m, events);
        if now {
            m.voice("entity.creaking.unfreeze", events);
        } else {
            stop_in_place(m);
            m.voice("entity.creaking.freeze", events);
        }
        m.extra.flag2 = !now;
    }
}
/// The clocks and keyframe states `Creaking.aiStep` and
/// `setupAnimationStates` run (the server's and a client's). 1.21.3 has no
/// death animation state (`CreakingAnimation` is walk, attack and
/// invulnerable only) and no eye blink.
pub fn animate(m: &mut Mob) {
    for slot in [INVULNERABLE, ATTACKING] {
        if m.extra.ints[slot] > 0 {
            m.extra.ints[slot] -= 1;
        }
    }
    let age = m.age as f32;
    m.anim.states[0].animate_when(m.extra.ints[ATTACKING] > 0, age);
    m.anim.states[1].animate_when(m.extra.ints[INVULNERABLE] > 0, age);
}
/// `Mob.stopInPlace`.
pub fn stop_in_place(m: &mut Mob) {
    m.nav_stop();
    m.ai.xxa = 0.0;
    m.ai.yya = 0.0;
    m.ai.zza = 0.0;
    m.ai.speed = 0.0;
    m.velocity = horizon_core::geometry::Vec3::ZERO;
    m.extra.leash_spin = 0.0;
}
/// `Entity.gameEvent(GameEvent.ENTITY_ACTION)` at the creaking.
fn entity_action(m: &Mob, events: &mut Vec<MobEvent>) {
    events.push(MobEvent::GameEvent {
        event: "minecraft:entity_action",
        at: [m.position.x, m.position.y, m.position.z],
        source: m.id,
        state: horizon_world::registry::BlockStateId(0),
    });
}
/// `Creaking.activate`.
fn activate(m: &mut Mob, events: &mut Vec<MobEvent>) {
    monster_brain::set_attack_target(m, Some(Who::Player));
    entity_action(m, events);
    m.voice("entity.creaking.activate", events);
    m.extra.flag = true;
}
/// `Creaking.deactivate` (inlined in 1.21.3's `checkCanMove`): the sound and
/// the flag, but no attack-target erase (1.21.4's `deactivate()` erases it).
fn deactivate(m: &mut Mob, events: &mut Vec<MobEvent>) {
    entity_action(m, events);
    m.voice("entity.creaking.deactivate", events);
    m.extra.flag = false;
}
/// `LivingEntity.isLookingAtMe(player, 0.5, false, true, eyeY, y + 0.5,
/// (eyeY + y) / 2)`: within the player's view cone and seen through
/// transparent blocks.
fn looked_at_by(m: &Mob, w: &MobWorld) -> bool {
    let Some(p) = &w.player else { return false };
    let look = normalize(p.look);
    let eye = m.eye_y();
    [eye, m.position.y + 0.5, (eye + m.position.y) / 2.0]
        .into_iter()
        .any(|y| {
            let d = normalize([
                m.position.x - p.position.x,
                y - p.eye[1],
                m.position.z - p.position.z,
            ]);
            let dot = look[0] * d[0] + look[1] * d[1] + look[2] * d[2];
            if dot <= 0.5 {
                return false;
            }
            // Player.hasLineOfSight(this, VISUAL, NONE, y).
            let from = Vec3::new(p.position.x, p.eye[1], p.position.z);
            let to = Vec3::new(m.position.x, y, m.position.z);
            to.distance(from) <= 128.0 && w.visual_clear_between(from, to)
        })
}
/// `Vec3.normalize`.
fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < f64::from(1.0e-5_f32) {
        [0.0; 3]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
/// `Creaking.checkCanMove`: false while looked at; also wakes and calms it.
/// 1.21.3 filters the nearby players on `isCreative()` only (1.21.4 uses
/// `canAttack` and `!isAlliedTo`), and deactivates only when the nearby list
/// is empty: players near but not looking leave it active.
fn check_can_move(m: &mut Mob, w: &MobWorld, events: &mut Vec<MobEvent>) -> bool {
    let players = monster_brain::nearest_players(m);
    let active = is_active(m);
    if players.is_empty() {
        if active {
            deactivate(m, events);
        }
        return true;
    }
    if let Some(p) = w.player.as_ref().filter(|_| players.contains(&Who::Player)) {
        // Creative players never wake it.
        if !p.creative {
            // GAZE_DISGUISE_EQUIPMENT hides the player once the creaking is awake.
            let disguised = p.head.as_deref() == Some("minecraft:carved_pumpkin");
            if (!active || !disguised) && looked_at_by(m, w) {
                if active {
                    return false;
                }
                if m.distance_sqr(p.position) < ACTIVATION_RANGE_SQ {
                    activate(m, events);
                    return false;
                }
            }
        }
    }
    true
}
/// `CreakingModel.setupAnim`: 1.21.3 resets every part and never sets the
/// head rotation (1.21.4 sets it from the render state); the walk runs at
/// 5.5, 3.0, and there is no death animation to apply.
pub fn anim(m: &Mob, s: &State, p: &mut Poses, animations: &HashMap<String, Animation>) {
    let get = |n: &str| animations.get(&format!("CreakingAnimation.CREAKING_{n}"));
    if can_move(m)
        && let Some(walk) = get("WALK")
    {
        walk.apply_walk(s.pos, s.speed, 5.5, 3.0, p);
    }
    for (state, name) in [
        (&m.anim.states[0], "ATTACK"),
        (&m.anim.states[1], "INVULNERABLE"),
    ] {
        if let (Some(ms), Some(a)) = (state.millis(s.age), get(name)) {
            a.apply(ms, 1.0, p);
        }
    }
}
/// The creaking species exists in the species table.
pub fn is_creaking(m: &Mob) -> bool {
    m.species() == Species::Creaking
}
/// `Creaking.canUsePortal`: a creaking bound to a heart never travels through
/// a portal, since its heart stays behind; one without a heart goes through
/// like any other monster.
pub fn can_use_portal(m: &Mob) -> bool {
    !heart_bound(m)
}
#[cfg(test)]
mod portal_tests {
    use super::*;
    use crate::mobs::sensor_scan_tests::kind;
    use std::sync::Arc;

    fn mob(species: Species) -> Mob {
        let mut kind = (*kind()).clone();
        kind.species = species;
        Mob::new(1, Arc::new(kind), Vec3::ZERO, 0.0)
    }

    /// `Creaking.canUsePortal`: the creaking's own `!isHeartBound()`; a home
    /// point another species keeps (a wolf's bed) is not a heart, so it does
    /// not stop that mob from travelling.
    #[test]
    fn only_a_creaking_bound_to_a_heart_is_refused_the_portal() {
        let mut m = mob(Species::Creaking);
        assert!(!heart_bound(&m), "born free");
        assert!(
            crate::mobs::mob_can_use_portal(&m),
            "a free creaking travels"
        );
        m.extra.home = Some([4, 64, -7]);
        assert!(heart_bound(&m));
        assert!(
            !crate::mobs::mob_can_use_portal(&m),
            "a creaking bound to its heart must not leave it behind"
        );
        let mut wolf = mob(Species::Wolf);
        wolf.extra.home = Some([4, 64, -7]);
        assert!(!heart_bound(&wolf));
        assert!(crate::mobs::mob_can_use_portal(&wolf));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::DamageKind;
    use crate::mobs::sensor_scan_tests::kind;
    use std::sync::Arc;

    /// Creaking.activate and deactivate post ENTITY_ACTION, for the sculk sensors and
    /// wardens nearby.
    #[test]
    fn activating_and_deactivating_post_entity_action() {
        let mut m = creaking();
        let id = m.id;
        let action = |events: &[MobEvent]| {
            events.iter().any(|e| {
                matches!(e, MobEvent::GameEvent { event, source, .. }
                    if *event == "minecraft:entity_action" && *source == id)
            })
        };
        let mut events = Vec::new();
        activate(&mut m, &mut events);
        assert!(action(&events), "activating posts entity_action");
        let mut events = Vec::new();
        deactivate(&mut m, &mut events);
        assert!(action(&events), "deactivating posts entity_action");
    }

    /// A creaking with no heart bound to it, at the origin.
    fn creaking() -> Mob {
        let mut kind = kind();
        let k = Arc::make_mut(&mut kind);
        k.id = "minecraft:creaking".into();
        k.species = Species::Creaking;
        // The creaking row of the species table, hurt sound and all.
        k.sounds = [
            "entity.creaking.ambient",
            "entity.generic.hurt",
            "entity.creaking.death",
        ];
        Mob::new(1, kind, Vec3::ZERO, 0.0)
    }

    /// The sounds a hit on `m` left in its outbox.
    fn hurt_sounds(m: &Mob) -> Vec<&'static str> {
        m.outbox
            .iter()
            .filter_map(|e| match e {
                MobEvent::Sound(s, ..) => Some(*s),
                _ => None,
            })
            .collect()
    }

    /// `Creaking.getHurtSound` sways unconditionally in 1.21.3 (1.21.4
    /// answers the sway only for a heart-bound creaking, and a monster's
    /// hurt otherwise).
    #[test]
    fn a_creaking_with_no_heart_sways_when_hurt() {
        let mut m = creaking();
        assert!(m.damage(1.0, Damage::player([0.0, 0.0, 1.0])));
        assert_eq!(
            hurt_sounds(&m),
            ["entity.creaking.sway"],
            "an unbound creaking sways like any other creaking"
        );
    }

    #[test]
    fn a_heart_bound_creaking_sways_when_a_blow_gets_through() {
        // Only #bypasses_invulnerability reaches a bound creaking
        // (Creaking.hurtServer hands those straight to Monster), and that is
        // the blow whose hurt sound Creaking.getHurtSound answers with the sway.
        let mut m = creaking();
        m.extra.home = Some([0, 64, 0]);
        assert!(m.damage(1.0, Damage::of(DamageKind::OutOfWorld)));
        assert_eq!(
            hurt_sounds(&m),
            ["entity.creaking.sway"],
            "a heart-bound creaking sways"
        );
    }

    #[test]
    fn a_giant_hurts_and_dies_like_a_monster() {
        // Giant overrides none of Monster's sounds, so its hurt and death are
        // the hostile pair.
        let mut m = creaking();
        let k = Arc::make_mut(&mut m.kind);
        k.id = "minecraft:giant".into();
        k.species = Species::Giant;
        k.sounds = ["", "entity.generic.hurt", "entity.generic.death"];
        m.health = 100.0;
        assert!(m.damage(1.0, Damage::player([0.0, 0.0, 1.0])));
        assert_eq!(hurt_sounds(&m), ["entity.hostile.hurt"], "a giant's hurt");
        m.outbox.clear();
        // The invulnerability frames are over: the next blow is a full one.
        m.invulnerable = 0;
        assert!(m.damage(200.0, Damage::player([0.0, 0.0, 1.0])));
        assert!(!m.alive());
        assert_eq!(hurt_sounds(&m), ["entity.hostile.death"], "a giant's death");
    }
}
