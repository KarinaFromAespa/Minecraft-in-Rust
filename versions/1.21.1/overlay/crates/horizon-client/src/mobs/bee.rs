//! Bees (`Bee`): flying about (`FlyingMoveControl`, `BeeWanderGoal`), finding
//! flowers and hovering over them until they carry nectar
//! (`BeePollinateGoal`), `NeutralMob` anger at whoever hurts them, stinging
//! once and dying of it, and the hive and flower bookkeeping: finding a hive
//! with room nearby (`BeeLocateHiveGoal`), flying home at night, in the rain
//! or with nectar (`BeeGoToHiveGoal`) and going in (`BeeEnterHiveGoal`, done
//! by the host: [`MobEvent::EnterHive`]); the hive lets them out
//! (`crate::beehive`).
use super::{
    Damage, DamageKind, Mob, MobEvent, MobWorld, Species, Who,
    control::{LookKind, MoveKind},
    goals::{
        Breed, Cx, Float, FollowParent, Goal, HurtByTarget, MOVE, MeleeAttack, NearestTarget,
        Tempt, goal_clone, reduced,
    },
    nav::NavKind,
    path::PathType,
};
use crate::beehive::BeehiveExt;
use horizon_core::random::{LegacyRandom, RandomSource};

const FLAG_ROLL: u8 = 2;
const FLAG_HAS_STUNG: u8 = 4;
const FLAG_HAS_NECTAR: u8 = 8;

/// The bee's own fields (`Bee`'s instance state and its synced flags).
#[derive(Clone, Debug)]
pub struct Bee {
    /// `DATA_FLAGS_ID`: rolling, has stung, has nectar.
    pub flags: u8,
    /// `DATA_ANGER_END_TIME`, -1 when calm.
    pub anger_end: i64,
    /// `persistentAngerTarget`.
    pub angry_at: Option<Who>,
    pub roll: f32,
    pub roll_o: f32,
    pub time_since_sting: i32,
    pub ticks_without_nectar: i32,
    pub stay_out_of_hive: i32,
    pub crops_grown: i32,
    /// `remainingCooldownBeforeLocatingNewHive` and `...NewFlower`.
    pub hive_cooldown: i32,
    pub flower_cooldown: i32,
    pub flower: Option<[i32; 3]>,
    pub hive: Option<[i32; 3]>,
    pub under_water: i32,
    /// `BeePollinateGoal.pollinating`, read by the navigation and look control.
    pub pollinating: bool,
    /// `BeeGoToHiveGoal.blacklistedTargets`: the last three hives it gave up on.
    pub hive_blacklist: Vec<[i32; 3]>,
}
impl Default for Bee {
    fn default() -> Self {
        Self {
            flags: 0,
            anger_end: -1,
            angry_at: None,
            roll: 0.0,
            roll_o: 0.0,
            time_since_sting: 0,
            ticks_without_nectar: 0,
            stay_out_of_hive: 0,
            crops_grown: 0,
            hive_cooldown: 0,
            flower_cooldown: 0,
            flower: None,
            hive: None,
            under_water: 0,
            pollinating: false,
            hive_blacklist: Vec::new(),
        }
    }
}

fn st(m: &mut Mob) -> &mut Bee {
    m.extra.bee.get_or_insert_with(Default::default)
}
pub fn get(m: &Mob) -> Option<&Bee> {
    m.extra.bee.as_deref()
}
fn flag(m: &Mob, f: u8) -> bool {
    get(m).is_some_and(|b| b.flags & f != 0)
}
fn set_flag(m: &mut Mob, f: u8, value: bool) {
    let b = st(m);
    if value {
        b.flags |= f;
    } else {
        b.flags &= !f;
    }
}
pub fn has_nectar(m: &Mob) -> bool {
    flag(m, FLAG_HAS_NECTAR)
}
pub fn has_stung(m: &Mob) -> bool {
    flag(m, FLAG_HAS_STUNG)
}
pub fn rolling(m: &Mob) -> bool {
    flag(m, FLAG_ROLL)
}
/// A client's bee from the server's `DATA_FLAGS_ID` and `DATA_ANGER_END_TIME`
/// (the texture and the roll read them).
pub fn set_synced(m: &mut Mob, flags: Option<u8>, anger_end: Option<i64>) {
    let b = st(m);
    if let Some(flags) = flags {
        b.flags = flags;
    }
    if let Some(anger_end) = anger_end {
        b.anger_end = anger_end;
    }
}
/// `Bee.setHasNectar`: nectar resets the time without it.
pub fn set_has_nectar(m: &mut Mob, value: bool) {
    if value {
        st(m).ticks_without_nectar = 0;
    }
    set_flag(m, FLAG_HAS_NECTAR, value);
}
pub fn set_has_stung(m: &mut Mob, value: bool) {
    set_flag(m, FLAG_HAS_STUNG, value);
}
pub fn pollinating(m: &Mob) -> bool {
    m.species() == Species::Bee && get(m).is_some_and(|b| b.pollinating)
}
/// `BeeLookControl.resetXRotOnTick`: the pitch stays put while pollinating.
fn set_pollinating(m: &mut Mob, value: bool) {
    st(m).pollinating = value;
    m.ai.look.kind = if value {
        LookKind::Fixed
    } else {
        LookKind::Default
    };
}
/// `Mth.nextInt(random, min, max)`.
fn next_int(m: &mut Mob, min: i32, max: i32) -> i32 {
    m.random.next_int_between_inclusive(min, max).unwrap_or(min)
}

/// `Bee(EntityType, Level)` with `registerGoals` and `createNavigation`.
pub fn register(m: &mut Mob) {
    m.ai.mov.kind = MoveKind::Flying {
        max_turn: 20.0,
        hovers: true,
    };
    m.ai.nav.kind = NavKind::Flying;
    m.ai.nav.can_open_doors = false;
    m.set_malus(PathType::FireInNeighbor, -1.0);
    m.set_malus(PathType::Water, -1.0);
    m.set_malus(PathType::WaterBorder, 16.0);
    m.set_malus(PathType::Cocoa, -1.0);
    m.set_malus(PathType::Fence, -1.0);
    let tempt = m.kind.tempt.clone();
    let g = &mut m.ai.goals;
    g.add(0, BeeAttack(MeleeAttack::new(f64::from(1.4_f32), true)));
    g.add(1, EnterHive);
    g.add(2, Breed::new(1.0));
    g.add(3, Tempt::new(1.25, tempt, false));
    g.add(4, Pollinate::default());
    g.add(5, FollowParent::new(1.25));
    g.add(5, LocateHive);
    g.add(5, GoToHive::default());
    g.add(6, GoToKnownFlower::default());
    g.add(7, GrowCrop);
    g.add(8, Wander);
    g.add(9, Float);
    // FloatGoal's constructor lets the navigation float.
    m.ai.nav.can_float = true;
    let t = &mut m.ai.targets;
    t.add(1, HurtByTarget::new().alert().bee());
    t.add(2, BecomeAngryTarget::new());
    // ResetUniversalAngerTargetGoal only runs with the universalAnger rule.
    m.extra.bee = Some(Box::default());
    draw_cooldowns(m);
}
/// The random draw of the constructor: the field initialiser of the flower
/// cooldown (`Bee` has no validate goals in 1.21.1, so no validate draws).
/// The parity probe draws it again once the random is seeded.
pub fn draw_cooldowns(m: &mut Mob) {
    let locate = next_int(m, 20, 60);
    st(m).flower_cooldown = locate;
}

// --- NeutralMob -------------------------------------------------------------

/// `NeutralMob.isAngry`.
pub fn angry(m: &Mob, w: &MobWorld) -> bool {
    get(m).is_some_and(|b| b.anger_end > 0 && b.anger_end - w.game_time > 0)
}
/// `NeutralMob.stopBeingAngry`.
pub fn stop_being_angry(m: &mut Mob) {
    m.ai.last_hurt_by = None;
    m.ai.last_hurt_by_time = m.age as i32;
    m.ai.target = None;
    let b = st(m);
    b.angry_at = None;
    b.anger_end = -1;
}
/// `NeutralMob.playerDied`: the anger at the player who died ends.
pub fn forgive_dead_player(m: &mut Mob) {
    if get(m).and_then(|b| b.angry_at) == Some(Who::Player) {
        stop_being_angry(m);
    }
}
/// `Bee.startPersistentAngerTimer`: 20 to 39 seconds.
fn start_anger_timer(m: &mut Mob, w: &MobWorld) {
    let ticks = next_int(m, 400, 780);
    st(m).anger_end = w.game_time + i64::from(ticks);
}
/// `NeutralMob.isValidPlayerTarget`: not creative or spectator, and not on
/// Peaceful.
fn valid_player_target(w: &MobWorld) -> bool {
    w.difficulty.id != 0
        && w.player
            .as_ref()
            .is_some_and(|p| !p.creative && !p.spectator)
}
/// `NeutralMob.updatePersistentAnger(level, false)`.
fn update_persistent_anger(m: &mut Mob, w: &MobWorld) {
    let previous = m.ai.target;
    let angry_at = get(m).and_then(|b| b.angry_at);
    let dead_mob = |who: Who| match who {
        Who::Mob(id) => w.seen(id).is_none_or(|s| !s.alive),
        Who::Player => false,
    };
    if let Some(p) = previous
        && dead_mob(p)
        && angry_at == Some(p)
    {
        stop_being_angry(m);
        return;
    }
    if let Some(target) = m.ai.target
        && angry_at != Some(target)
    {
        st(m).angry_at = Some(target);
        start_anger_timer(m, w);
    }
    if angry_at.is_some() && !angry(m, w) {
        stop_being_angry(m);
    }
    if angry_at == Some(Who::Player) && !valid_player_target(w) {
        stop_being_angry(m);
    }
}
/// `beeCanTarget`: angry and still armed.
fn can_target(m: &Mob, w: &MobWorld) -> bool {
    angry(m, w) && !has_stung(m)
}

// --- the bee's ticks ----------------------------------------------------------

/// `Bee.tick` after `super.tick()`: nectar drips (positions drawn from the
/// level's random even on the server), then the roll.
pub fn tick(m: &mut Mob, level_random: &mut LegacyRandom) {
    if has_nectar(m) && get(m).is_some_and(|b| b.crops_grown < 10) && m.random.next_float() < 0.05 {
        let mut i = 0;
        while i < m.random.next_int_bound(2).unwrap_or(0) + 1 {
            let _ = (level_random.next_double(), level_random.next_double());
            i += 1;
        }
    }
    let roll = rolling(m);
    let b = st(m);
    b.roll_o = b.roll;
    b.roll = if roll {
        (b.roll + 0.2).min(1.0)
    } else {
        (b.roll - 0.24).max(0.0)
    };
}
/// `Bee.aiStep` after `super.aiStep()`.
pub fn ai_step(m: &mut Mob, w: &MobWorld) {
    let b = st(m);
    for c in [
        &mut b.stay_out_of_hive,
        &mut b.hive_cooldown,
        &mut b.flower_cooldown,
    ] {
        if *c > 0 {
            *c -= 1;
        }
    }
    let close = m
        .target_info(w)
        .is_some_and(|t| m.distance_sqr(t.position) < 4.0);
    let roll = angry(m, w) && !has_stung(m) && close;
    set_flag(m, FLAG_ROLL, roll);
    if m.age.is_multiple_of(20) && !hive_valid(m, w) {
        st(m).hive = None;
    }
}
/// `Bee.customServerAiStep`: drowning, the sting's slow death, the time
/// without nectar and the anger.
pub fn server_ai_step(m: &mut Mob, cx: &mut Cx) {
    let stung = has_stung(m);
    let in_water = m.fluids.in_water;
    let b = st(m);
    b.under_water = if in_water { b.under_water + 1 } else { 0 };
    if b.under_water > 20 {
        m.damage(1.0, Damage::of(DamageKind::Drown));
    }
    if stung {
        let b = st(m);
        b.time_since_sting += 1;
        let t = b.time_since_sting;
        if t % 5 == 0
            && m.random
                .next_int_bound((1200 - t).clamp(1, 1200))
                .unwrap_or(1)
                == 0
        {
            let health = m.health;
            m.damage(health, Damage::of(DamageKind::Generic));
        }
    }
    if !has_nectar(m) {
        st(m).ticks_without_nectar += 1;
    }
    update_persistent_anger(m, cx.w);
}
/// `Bee.hurtServer`: a hit ends pollinating.
pub fn hurt(m: &mut Mob) {
    set_pollinating(m, false);
}
/// `Bee.doHurtTarget`: a sting for the attack damage, poison on normal (10 s)
/// and hard (18 s), then the bee has stung and calms down.
pub fn sting(m: &mut Mob, who: Who, cx: &mut Cx) {
    let from = [m.position.x, m.position.y, m.position.z];
    let amount = (m.attrs.attack_damage as i32) as f32;
    // `Bee.doHurtTarget`: any living target is poisoned when the hit lands,
    // 10 s on normal and 18 s on hard. Easy adds none.
    let seconds = match cx.w.difficulty.id {
        2 => 10,
        3 => 18,
        _ => 0,
    };
    let source = Damage {
        kind: DamageKind::Sting,
        attacker: Some(Who::Mob(m.id)),
        from: Some(from),
        attacker_species: Some(Species::Bee),
    };
    match who {
        Who::Player => {
            cx.events.push(MobEvent::StingPlayer {
                amount,
                from,
                poison_ticks: seconds * 20,
            });
        }
        Who::Mob(id) if seconds > 0 => cx.events.push(MobEvent::AttackMobWithEffect {
            target: id,
            amount,
            source,
            effect: "minecraft:poison",
            ticks: seconds * 20,
            amplifier: 0,
        }),
        Who::Mob(id) => cx.events.push(MobEvent::AttackMob {
            target: id,
            amount,
            source,
        }),
    }
    set_has_stung(m, true);
    stop_being_angry(m);
    if !m.silent {
        cx.events
            .push(MobEvent::Sound("entity.bee.sting", from, 1.0, 1.0));
    }
}

// --- places -------------------------------------------------------------------

fn block_pos(m: &Mob) -> [i32; 3] {
    [
        m.position.x.floor() as i32,
        m.position.y.floor() as i32,
        m.position.z.floor() as i32,
    ]
}
/// `Bee.closerThan`: `Vec3i.closerThan` from the bee's block.
fn closer_than(m: &Mob, p: [i32; 3], dist: i32) -> bool {
    let b = block_pos(m);
    let d = |i: usize| f64::from(p[i] - b[i]);
    d(0) * d(0) + d(1) * d(1) + d(2) * d(2) < f64::from(dist * dist)
}
/// `Bee.isTooFarAway`: `TOO_FAR_DISTANCE` is 32 in 1.21.1 (48 in 1.21.2).
fn too_far(m: &Mob, p: [i32; 3]) -> bool {
    !closer_than(m, p, 32)
}
/// `Bee.isHiveValid`'s block-entity lookup: the hive, unless too far away
/// or its block entity is not a beehive (1.21.1 has no `getBeehiveBlockEntity`).
fn hive_entity<'a>(m: &Mob, w: &'a MobWorld) -> Option<&'a crate::beehive::Beehive> {
    let h = get(m)?.hive?;
    if too_far(m, h) {
        return None;
    }
    match w.world.block_entities.get(&(h[0], h[1], h[2])) {
        Some(crate::containers::BlockEntity::Beehive(hive)) => Some(hive),
        _ => None,
    }
}
fn hive_valid(m: &Mob, w: &MobWorld) -> bool {
    hive_entity(m, w).is_some()
}
/// `Bee.isHiveNearFire` (1.21.1): fire next to the hive's block entity —
/// no distance check, unlike the 1.21.2 form through `getBeehiveBlockEntity`.
fn hive_near_fire(m: &Mob, w: &MobWorld) -> bool {
    let Some(h) = get(m).and_then(|b| b.hive) else {
        return false;
    };
    (-1..=1).any(|dx| {
        (-1..=1).any(|dy| {
            (-1..=1).any(|dz| w.block_name(h[0] + dx, h[1] + dy, h[2] + dz) == "minecraft:fire")
        })
    })
}
/// `EnvironmentAttributes.BEES_STAY_IN_HIVE`: the overworld's night, or rain.
/// Night starts at day time 12541 (`Level.isNight` is `skyDarken >= 4`).
pub fn bees_stay_in_hive(w: &MobWorld) -> bool {
    let night = w.dimension_type.has_timeline("minecraft:day")
        && (12541..23460).contains(&w.day_time.rem_euclid(24000));
    night || w.raining
}
fn tired_of_looking_for_nectar(m: &Mob) -> bool {
    get(m).is_some_and(|b| b.ticks_without_nectar > 3600)
}
/// `Bee.wantsToEnterHive`.
fn wants_to_enter_hive(m: &Mob, w: &MobWorld) -> bool {
    let Some(b) = get(m) else { return false };
    if b.stay_out_of_hive > 0 || b.pollinating || has_stung(m) || m.ai.target.is_some() {
        return false;
    }
    (has_nectar(m) || tired_of_looking_for_nectar(m) || bees_stay_in_hive(w))
        && !hive_near_fire(m, w)
}
/// `Bee.setHivePos`.
pub fn set_hive(m: &mut Mob, hive: Option<[i32; 3]>) {
    st(m).hive = hive;
}
/// `Bee.setSavedFlowerPos`.
pub fn set_flower(m: &mut Mob, flower: Option<[i32; 3]>) {
    st(m).flower = flower;
}
/// `Bee.dropOffNectar`.
pub fn drop_off_nectar(m: &mut Mob) {
    set_has_nectar(m, false);
    st(m).crops_grown = 0;
}
/// `Bee.setStayOutOfHiveCountdown`: the bee will not enter a hive for 400
/// ticks (the hive passes that when a sedated hive lets its bees out).
pub fn set_stay_out_of_hive_countdown(m: &mut Mob) {
    st(m).stay_out_of_hive = 400;
}
fn drop_hive(m: &mut Mob) {
    let b = st(m);
    b.hive = None;
    b.hive_cooldown = 200;
}
/// `Bee.isFlowerValid`: the flower's chunk is loaded and its state is in
/// `#minecraft:flowers`.
fn is_flower_valid(w: &MobWorld, f: [i32; 3]) -> bool {
    w.world.loaded(f[0], f[2]) && w.has_tag("minecraft:flowers", w.block_name(f[0], f[1], f[2]))
}
/// `Bee.attractsBees`: `BeePollinateGoal.VALID_POLLINATION_BLOCKS` — a
/// flower that is not waterlogged, and a sunflower only on its upper half.
pub fn attracts_bees(w: &MobWorld, p: [i32; 3]) -> bool {
    let name = w.block_name(p[0], p[1], p[2]);
    if !w.has_tag("minecraft:flowers", name) {
        return false;
    }
    if w.prop(p[0], p[1], p[2], "waterlogged") == Some("true") {
        return false;
    }
    name != "minecraft:sunflower" || w.prop(p[0], p[1], p[2], "half") == Some("upper")
}
/// `Bee.pathfindRandomlyTowards`.
fn pathfind_randomly_towards(m: &mut Mob, w: &MobWorld, p: [i32; 3]) {
    let target = [
        f64::from(p[0]) + 0.5,
        f64::from(p[1]),
        f64::from(p[2]) + 0.5,
    ];
    let here = block_pos(m);
    let y_delta = target[1] as i32 - here[1];
    let y_adjust = if y_delta > 2 {
        4
    } else if y_delta < -2 {
        -4
    } else {
        0
    };
    let dist = (p[0] - here[0]).abs() + (p[1] - here[1]).abs() + (p[2] - here[2]).abs();
    let (h, v) = if dist < 15 {
        (dist / 2, dist / 2)
    } else {
        (6, 8)
    };
    let max_rad = f64::from((std::f64::consts::PI / 10.0) as f32);
    if let Some(at) = m.air_random_pos_towards(w, h, v, y_adjust, target, max_rad) {
        m.ai.nav.max_visited_multiplier = 0.5;
        m.nav_move_to(w, at, 1.0);
    }
}

/// `BlockPos`'s spiral step used by `findNearestBlock`: `0, 1, -1, 2, -2, ...`
/// up to `range` in absolute value.
fn spiral(range: i32) -> impl Iterator<Item = i32> {
    let mut v: i32 = 0;
    std::iter::from_fn(move || {
        if v.abs() > range {
            return None;
        }
        let out = v;
        v = if v > 0 { -v } else { 1 - v };
        Some(out)
    })
}

// --- goals ----------------------------------------------------------------------

/// `BaseBeeGoal`: none of these run while the bee is angry.
fn calm(m: &Mob, w: &MobWorld) -> bool {
    !angry(m, w)
}

/// `BeeAttackGoal`: a melee attack while angry and armed.
#[derive(Clone, Debug)]
struct BeeAttack(MeleeAttack);
impl Goal for BeeAttack {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeAttackGoal"
    }
    fn flags(&self) -> u8 {
        self.0.flags()
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        self.0.can_use(m, cx) && can_target(m, cx.w)
    }
    fn can_continue(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        self.0.can_continue(m, cx) && can_target(m, cx.w)
    }
    fn start(&mut self, m: &mut Mob, cx: &mut Cx) {
        self.0.start(m, cx);
    }
    fn stop(&mut self, m: &mut Mob, cx: &mut Cx) {
        self.0.stop(m, cx);
    }
    fn every_tick(&self) -> bool {
        self.0.every_tick()
    }
    fn tick(&mut self, m: &mut Mob, cx: &mut Cx) {
        self.0.tick(m, cx);
    }
}

/// `BeeBecomeAngryTargetGoal`: the player it is angry at, while armed.
#[derive(Clone, Debug)]
struct BecomeAngryTarget(NearestTarget);
impl BecomeAngryTarget {
    fn new() -> Self {
        Self(
            NearestTarget::player(true)
                .interval(10)
                .gate(can_target)
                // NeutralMob.isAngryAt: the persistent anger target, or
                // every player under the `universal_anger` rule.
                .when(|m, w| {
                    get(m).is_some_and(|b| {
                        b.angry_at == Some(Who::Player)
                            || (w.universal_anger && b.angry_at.is_none() && angry(m, w))
                    })
                }),
        )
    }
}
impl Goal for BecomeAngryTarget {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeBecomeAngryTargetGoal"
    }
    fn flags(&self) -> u8 {
        self.0.flags()
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        self.0.can_use(m, cx)
    }
    fn can_continue(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        can_target(m, cx.w) && m.ai.target.is_some() && self.0.can_continue(m, cx)
    }
    fn start(&mut self, m: &mut Mob, cx: &mut Cx) {
        self.0.start(m, cx);
    }
    fn stop(&mut self, m: &mut Mob, cx: &mut Cx) {
        self.0.stop(m, cx);
    }
}

/// `BeeEnterHiveGoal`: into the hive beside it, or forget it when full.
#[derive(Clone, Debug)]
struct EnterHive;
impl Goal for EnterHive {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeEnterHiveGoal"
    }
    fn flags(&self) -> u8 {
        0
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        let close = get(m).and_then(|b| b.hive).is_some_and(|h| {
            let d = |i: usize, v: f64| f64::from(h[i]) + 0.5 - v;
            let (x, y, z) = (d(0, m.position.x), d(1, m.position.y), d(2, m.position.z));
            x * x + y * y + z * z < 4.0
        });
        let mut enter = false;
        if close && wants_to_enter_hive(m, cx.w) {
            match hive_entity(m, cx.w).map(|h| h.full()) {
                Some(false) => enter = true,
                Some(true) => st(m).hive = None,
                None => {}
            }
        }
        enter && calm(m, cx.w)
    }
    fn can_continue(&mut self, _m: &mut Mob, _cx: &mut Cx) -> bool {
        false
    }
    fn start(&mut self, m: &mut Mob, cx: &mut Cx) {
        if let Some(hive) = get(m).and_then(|b| b.hive).filter(|_| hive_valid(m, cx.w)) {
            cx.events.push(MobEvent::EnterHive { mob: m.id, hive });
        }
    }
}

/// `BeePollinateGoal`: fly to a flower within five blocks and hover about
/// over it; after 400 ticks there the bee carries nectar.
#[derive(Clone, Debug, Default)]
struct Pollinate {
    successful: i32,
    last_sound: i32,
    hover: Option<[f64; 3]>,
    ticks: i32,
}
impl Pollinate {
    fn long_enough(&self) -> bool {
        self.successful > 400
    }
    /// `findNearbyFlower` (1.21.1): `findNearestBlock` — the first flower in
    /// a spiral out from the bee's block, no path check and no
    /// unreachable-flower cache (both are 1.21.2). The spiral steps
    /// `0, 1, -1, 2, -2, ...` on each axis, y outermost (`-1, 0, -2, 1, ...`).
    fn find_flower(&mut self, m: &mut Mob, w: &MobWorld) -> Option<[i32; 3]> {
        let here = block_pos(m);
        let mut y = 0;
        while y <= 5 {
            for range in 0..5 {
                for x in spiral(range) {
                    for z in spiral(range) {
                        let p = [here[0] + x, here[1] + y - 1, here[2] + z];
                        let d = |i: usize| f64::from(p[i] - here[i]);
                        let close = d(0) * d(0) + d(1) * d(1) + d(2) * d(2) < 5.0 * 5.0;
                        if close && attracts_bees(w, p) {
                            return Some(p);
                        }
                    }
                }
            }
            y = if y > 0 { -y } else { 1 - y };
        }
        None
    }
    fn set_wanted(&self, m: &mut Mob) {
        if let Some(h) = self.hover {
            m.ai.mov.set_wanted(h[0], h[1], h[2], f64::from(0.35_f32));
        }
    }
    fn offset(m: &mut Mob) -> f64 {
        f64::from((m.random.next_float() * 2.0 - 1.0) * 0.333_333_34)
    }
}
impl Goal for Pollinate {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeePollinateGoal"
    }
    fn flags(&self) -> u8 {
        MOVE
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        let usable =
            if get(m).is_some_and(|b| b.flower_cooldown > 0) || has_nectar(m) || cx.w.raining {
                false
            } else if let Some(p) = self.find_flower(m, cx.w) {
                st(m).flower = Some(p);
                let at = [
                    f64::from(p[0]) + 0.5,
                    f64::from(p[1]) + 0.5,
                    f64::from(p[2]) + 0.5,
                ];
                m.nav_move_to(cx.w, at, f64::from(1.2_f32));
                true
            } else {
                let cooldown = next_int(m, 20, 60);
                st(m).flower_cooldown = cooldown;
                false
            };
        usable && calm(m, cx.w)
    }
    fn can_continue(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        let go = if !pollinating(m) || get(m).is_none_or(|b| b.flower.is_none()) || cx.w.raining {
            false
        } else if self.long_enough() {
            m.random.next_float() < 0.2
        } else if m.age.is_multiple_of(20)
            && get(m)
                .and_then(|b| b.flower)
                .is_some_and(|f| !is_flower_valid(cx.w, f))
        {
            // `BeePollinateGoal.canBeeContinueToUse` (1.21.1): every 20 ticks
            // a flower that stopped being one is forgotten.
            st(m).flower = None;
            false
        } else {
            true
        };
        go && calm(m, cx.w)
    }
    fn start(&mut self, m: &mut Mob, _cx: &mut Cx) {
        self.successful = 0;
        self.ticks = 0;
        self.last_sound = 0;
        set_pollinating(m, true);
        st(m).ticks_without_nectar = 0;
    }
    fn stop(&mut self, m: &mut Mob, _cx: &mut Cx) {
        if self.long_enough() {
            set_has_nectar(m, true);
        }
        set_pollinating(m, false);
        m.nav_stop();
        st(m).flower_cooldown = 200;
    }
    fn every_tick(&self) -> bool {
        true
    }
    fn tick(&mut self, m: &mut Mob, _cx: &mut Cx) {
        let Some(f) = get(m).and_then(|b| b.flower) else {
            return;
        };
        self.ticks += 1;
        if self.ticks > 600 {
            // 1.21.1: the flower is just forgotten — no cooldown, still
            // pollinating until `stop` runs.
            st(m).flower = None;
            return;
        }
        let flower = [
            f64::from(f[0]) + 0.5,
            f64::from(f[1]) + f64::from(0.6_f32),
            f64::from(f[2]) + 0.5,
        ];
        if m.distance_to(flower) > 1.0 {
            self.hover = Some(flower);
            self.set_wanted(m);
            return;
        }
        let hover = *self.hover.get_or_insert(flower);
        let arrived = m.distance_to(hover) <= 0.1;
        if !arrived && self.ticks > 600 {
            st(m).flower = None;
            return;
        }
        let mut set_wanted = true;
        if arrived {
            if m.random.next_int_bound(25).unwrap_or(1) == 0 {
                let x = flower[0] + Self::offset(m);
                let z = flower[2] + Self::offset(m);
                self.hover = Some([x, flower[1], z]);
                m.nav_stop();
            } else {
                set_wanted = false;
            }
            m.look_at(flower);
        }
        if set_wanted {
            self.set_wanted(m);
        }
        self.successful += 1;
        if m.random.next_float() < 0.05 && self.successful > self.last_sound + 60 {
            self.last_sound = self.successful;
            if !m.silent {
                let at = [m.position.x, m.position.y, m.position.z];
                m.outbox
                    .push(MobEvent::Sound("entity.bee.pollinate", at, 1.0, 1.0));
            }
        }
    }
}

/// `BeeLocateHiveGoal`: the nearest bee home with room within 20 blocks,
/// skipping the ones `BeeGoToHiveGoal` gave up on (unless that is all).
#[derive(Clone, Debug)]
struct LocateHive;
impl Goal for LocateHive {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeLocateHiveGoal"
    }
    fn flags(&self) -> u8 {
        0
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        let b = get(m);
        let usable = b.is_some_and(|b| b.hive_cooldown == 0 && b.hive.is_none())
            && wants_to_enter_hive(m, cx.w);
        usable && calm(m, cx.w)
    }
    fn can_continue(&mut self, _m: &mut Mob, _cx: &mut Cx) -> bool {
        false
    }
    fn start(&mut self, m: &mut Mob, cx: &mut Cx) {
        st(m).hive_cooldown = 200;
        let hives = hives_with_space(m, cx.w);
        let b = st(m);
        let pick = hives
            .iter()
            .find(|h| !b.hive_blacklist.contains(h))
            .copied();
        if pick.is_none() && !hives.is_empty() {
            b.hive_blacklist.clear();
        }
        b.hive = pick.or_else(|| hives.first().copied()).or(b.hive);
    }
}

/// `findNearbyHivesWithSpace`: the bee homes (`PoiTypeTags.BEE_HOME`)
/// within 20 blocks whose hive has room, nearest first.
fn hives_with_space(m: &Mob, w: &MobWorld) -> Vec<[i32; 3]> {
    let here = block_pos(m);
    let dist = |p: &[i32; 3]| {
        let d = |i: usize| i64::from(p[i] - here[i]);
        d(0) * d(0) + d(1) * d(1) + d(2) * d(2)
    };
    let mut hives: Vec<[i32; 3]> = w
        .world
        .block_entities
        .iter()
        .filter_map(|(&(x, y, z), e)| match e {
            crate::containers::BlockEntity::Beehive(h) if !h.full() => Some([x, y, z]),
            _ => None,
        })
        .filter(|p| {
            dist(p) <= 20 * 20 && w.has_tag("minecraft:beehives", w.block_name(p[0], p[1], p[2]))
        })
        .collect();
    hives.sort_by_key(|p| (dist(p), *p));
    hives
}

/// `BeeGoToHiveGoal`: home when it wants to go in.
#[derive(Clone, Debug, Default)]
struct GoToHive {
    travelling: i32,
    last_path: Option<super::path::Path>,
    stuck: i32,
}
impl GoToHive {
    fn reached(m: &Mob, p: [i32; 3]) -> bool {
        closer_than(m, p, 2)
            || m.ai
                .nav
                .path
                .as_ref()
                .is_some_and(|path| path.target == p && path.reached && path.is_done())
    }
    fn drop_and_blacklist(&mut self, m: &mut Mob) {
        let b = st(m);
        if let Some(h) = b.hive {
            b.hive_blacklist.push(h);
            while b.hive_blacklist.len() > 3 {
                b.hive_blacklist.remove(0);
            }
        }
        drop_hive(m);
    }
    fn pathfind_directly(m: &mut Mob, w: &MobWorld, p: [i32; 3]) -> bool {
        // `BeeGoToHiveGoal.pathfindDirectlyTowards` (1.21.1) always passes
        // distance 2 to `moveTo`.
        m.ai.nav.max_visited_multiplier = 10.0;
        let path = m.create_path_to(w, p, 2);
        m.nav_move_to_path(w, path, 1.0);
        m.ai.nav.path.as_ref().is_some_and(|path| path.reached)
    }
}
impl Goal for GoToHive {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeGoToHiveGoal"
    }
    fn flags(&self) -> u8 {
        MOVE
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        // `BeeGoToHiveGoal.canBeeUse` (1.21.1) has no too-far gate; the
        // 1.21.2 `!isTooFarAway(hivePos)` check is not there.
        let usable = get(m).and_then(|b| b.hive).is_some_and(|h| {
            m.ai.home.is_none()
                && wants_to_enter_hive(m, cx.w)
                && !Self::reached(m, h)
                && cx
                    .w
                    .has_tag("minecraft:beehives", cx.w.block_name(h[0], h[1], h[2]))
        });
        usable && calm(m, cx.w)
    }
    fn start(&mut self, _m: &mut Mob, _cx: &mut Cx) {
        self.travelling = 0;
        self.stuck = 0;
    }
    fn stop(&mut self, m: &mut Mob, _cx: &mut Cx) {
        self.travelling = 0;
        self.stuck = 0;
        m.nav_stop();
        m.ai.nav.max_visited_multiplier = 1.0;
    }
    fn tick(&mut self, m: &mut Mob, cx: &mut Cx) {
        let Some(h) = get(m).and_then(|b| b.hive) else {
            return;
        };
        self.travelling += 1;
        if self.travelling > reduced(600) {
            self.drop_and_blacklist(m);
        } else if !m.ai.nav.is_in_progress() {
            if !closer_than(m, h, 16) {
                if too_far(m, h) {
                    drop_hive(m);
                } else {
                    pathfind_randomly_towards(m, cx.w, h);
                }
            } else if !Self::pathfind_directly(m, cx.w, h) {
                self.drop_and_blacklist(m);
            } else if let Some(last) = &self.last_path
                && m.ai
                    .nav
                    .path
                    .as_ref()
                    .is_some_and(|p| p.same_as(Some(last)))
            {
                self.stuck += 1;
                if self.stuck > 60 {
                    drop_hive(m);
                    self.stuck = 0;
                }
            } else {
                self.last_path = m.ai.nav.path.clone();
            }
        }
    }
}

/// `BeeGoToKnownFlowerGoal`: back to the remembered flower after 2400 ticks
/// without nectar (`TICKS_BEFORE_GOING_TO_KNOWN_FLOWER` in 1.21.1).
#[derive(Clone, Debug, Default)]
struct GoToKnownFlower {
    travelling: i32,
}
impl Goal for GoToKnownFlower {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeGoToKnownFlowerGoal"
    }
    fn flags(&self) -> u8 {
        MOVE
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        let usable = get(m).is_some_and(|b| {
            b.flower.is_some_and(|f| {
                m.ai.home.is_none()
                    && b.ticks_without_nectar > 2400
                    && is_flower_valid(cx.w, f)
                    && !closer_than(m, f, 2)
            })
        });
        usable && calm(m, cx.w)
    }
    fn start(&mut self, _m: &mut Mob, _cx: &mut Cx) {
        self.travelling = 0;
    }
    fn stop(&mut self, m: &mut Mob, _cx: &mut Cx) {
        self.travelling = 0;
        m.nav_stop();
        m.ai.nav.max_visited_multiplier = 1.0;
    }
    fn tick(&mut self, m: &mut Mob, cx: &mut Cx) {
        let Some(f) = get(m).and_then(|b| b.flower) else {
            return;
        };
        self.travelling += 1;
        if self.travelling > reduced(600) {
            // 1.21.1: the flower is just forgotten, no cooldown draw.
            st(m).flower = None;
        } else if !m.ai.nav.is_in_progress() {
            if too_far(m, f) {
                st(m).flower = None;
            } else {
                pathfind_randomly_towards(m, cx.w, f);
            }
        }
    }
}

/// `BeeGrowCropGoal`: a bee with nectar and a hive grows crops below it.
#[derive(Clone, Debug)]
struct GrowCrop;
impl Goal for GrowCrop {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeGrowCropGoal"
    }
    fn flags(&self) -> u8 {
        0
    }
    fn can_use(&mut self, m: &mut Mob, cx: &mut Cx) -> bool {
        // The 0.3 roll comes only after the crop count: it draws randomness.
        let usable = get(m).is_none_or(|b| b.crops_grown < 10)
            && m.random.next_float() >= 0.3
            && has_nectar(m)
            && hive_valid(m, cx.w);
        usable && calm(m, cx.w)
    }
    fn tick(&mut self, m: &mut Mob, cx: &mut Cx) {
        if m.random.next_int_bound(reduced(30)).unwrap_or(1) != 0 {
            return;
        }
        let here = block_pos(m);
        for i in 1..=2 {
            let p = [here[0], here[1] - i, here[2]];
            if let Some(state) = bonemealed_cave_vines(cx.w, p) {
                // `BeeGrowCropGoal.tick` (1.21.1): cave vines are bonemealed,
                // not grown — berries, no spark, no count.
                cx.events.push(MobEvent::SetBlock { pos: p, state });
            } else if let Some(state) = grown(cx.w, p) {
                // The growth sparks (level event 2011), then the crop.
                cx.events.push(MobEvent::LevelEvent {
                    id: 2011,
                    pos: p,
                    data: 15,
                });
                cx.events.push(MobEvent::SetBlock { pos: p, state });
                st(m).crops_grown += 1;
            }
        }
    }
}
/// The state a bee grows a `bee_growables` block to, if it can grow.
fn grown(w: &MobWorld, p: [i32; 3]) -> Option<horizon_world::registry::BlockStateId> {
    let name = w.block_name(p[0], p[1], p[2]);
    if !w.has_tag("minecraft:bee_growables", name) {
        return None;
    }
    let state = w.registry.state(w.world.block(p[0], p[1], p[2]))?;
    let (key, max) = match name {
        "minecraft:beetroots" => ("age", 3),
        // TorchflowerCropBlock.getStateForAge(2): the flower itself.
        "minecraft:torchflower_crop" => {
            let age: i32 = state.properties.get("age")?.parse().ok()?;
            return if age + 1 >= 2 {
                w.registry.default_state("minecraft:torchflower")
            } else {
                let mut s = state.clone();
                s.properties.insert("age".into(), (age + 1).to_string());
                w.registry.id(&s)
            };
        }
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => ("age", 7),
        "minecraft:melon_stem" | "minecraft:pumpkin_stem" => ("age", 7),
        "minecraft:sweet_berry_bush" => ("age", 3),
        _ => return None,
    };
    let age: i32 = state.properties.get(key)?.parse().ok()?;
    if age >= max {
        return None;
    }
    let mut s = state.clone();
    s.properties.insert(key.into(), (age + 1).to_string());
    w.registry.id(&s)
}

/// The state a bee bonemeals cave vines to (`CaveVinesBlock.performBonemeal`:
/// berries), called directly by `BeeGrowCropGoal.tick` in 1.21.1 without
/// the `isValidBonemealTarget` check — and without the growth spark or
/// count. Berries already on means no block change (`Level.setBlock` is a
/// no-op on the same state), so nothing is emitted.
fn bonemealed_cave_vines(
    w: &MobWorld,
    p: [i32; 3],
) -> Option<horizon_world::registry::BlockStateId> {
    let name = w.block_name(p[0], p[1], p[2]);
    if !matches!(name, "minecraft:cave_vines" | "minecraft:cave_vines_plant")
        || !w.has_tag("minecraft:bee_growables", name)
    {
        return None;
    }
    let state = w.registry.state(w.world.block(p[0], p[1], p[2]))?;
    if state.properties.get("berries").map(String::as_str) == Some("true") {
        return None;
    }
    let mut s = state.clone();
    s.properties.insert("berries".into(), "true".into());
    w.registry.id(&s)
}

/// `BeeWanderGoal`: hover to a random spot ahead (or back towards a far hive).
#[derive(Clone, Debug)]
struct Wander;
impl Goal for Wander {
    goal_clone!();
    fn name(&self) -> &'static str {
        "BeeWanderGoal"
    }
    fn flags(&self) -> u8 {
        MOVE
    }
    fn can_use(&mut self, m: &mut Mob, _cx: &mut Cx) -> bool {
        m.ai.nav.is_done() && m.random.next_int_bound(10).unwrap_or(1) == 0
    }
    fn can_continue(&mut self, m: &mut Mob, _cx: &mut Cx) -> bool {
        m.ai.nav.is_in_progress()
    }
    fn start(&mut self, m: &mut Mob, cx: &mut Cx) {
        // Back towards a valid hive farther than 22 blocks, else ahead.
        let far_hive = get(m)
            .and_then(|b| b.hive)
            .filter(|&h| hive_valid(m, cx.w) && !closer_than(m, h, 22));
        let dir = match far_hive {
            Some(h) => {
                let v = [
                    f64::from(h[0]) + 0.5 - m.position.x,
                    f64::from(h[1]) + 0.5 - m.position.y,
                    f64::from(h[2]) + 0.5 - m.position.z,
                ];
                // Vec3.normalize.
                let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                if len < 1.0E-5 {
                    [0.0; 3]
                } else {
                    v.map(|c| c / len)
                }
            }
            None => m.view_vector(),
        };
        let max_rad = f64::from(std::f32::consts::FRAC_PI_2);
        let at = m
            .hover_random_pos(cx.w, 8, 7, dir[0], dir[2], max_rad, 3, 1)
            .or_else(|| m.air_and_water_random_pos(cx.w, 8, 4, -2, dir[0], dir[2]));
        if let Some(at) = at {
            let p = [
                at[0].floor() as i32,
                at[1].floor() as i32,
                at[2].floor() as i32,
            ];
            let path = m.create_path_to(cx.w, p, 1);
            m.nav_move_to_path(cx.w, path, 1.0);
        }
    }
}

/// `FlyingPathNavigation.isStableDestination` for bees: anything above
/// something not air.
pub fn stable_destination(w: &MobWorld, p: [i32; 3]) -> bool {
    !w.facts.is_air(w.world.block(p[0], p[1] - 1, p[2]))
}
/// `Bee.addAdditionalSaveData` (and NeutralMob's `anger_end_time`).
pub fn to_nbt(m: &Mob, map: &mut horizon_world::nbt::Compound) {
    use horizon_world::nbt::Tag;
    let b = get(m).cloned().unwrap_or_default();
    for (key, pos) in [("hive_pos", b.hive), ("flower_pos", b.flower)] {
        match pos {
            Some(p) => {
                map.insert(key.into(), Tag::IntArray(p.to_vec()));
            }
            None => {
                map.remove(&key.into());
            }
        }
    }
    map.insert("HasNectar".into(), Tag::Byte(i8::from(has_nectar(m))));
    map.insert("HasStung".into(), Tag::Byte(i8::from(has_stung(m))));
    map.insert(
        "TicksSincePollination".into(),
        Tag::Int(b.ticks_without_nectar),
    );
    map.insert("CannotEnterHiveTicks".into(), Tag::Int(b.stay_out_of_hive));
    map.insert("CropsGrownSincePollination".into(), Tag::Int(b.crops_grown));
    map.insert("anger_end_time".into(), Tag::Long(b.anger_end));
}
/// `Bee.readAdditionalSaveData`.
pub fn from_nbt(m: &mut Mob, tag: &horizon_world::nbt::Tag) {
    use horizon_world::nbt::Tag;
    let int = |k: &str| match tag.get(k) {
        Some(Tag::Int(v)) => Some(*v),
        Some(Tag::Byte(v)) => Some(i32::from(*v)),
        _ => None,
    };
    let pos = |k: &str| match tag.get(k) {
        Some(Tag::IntArray(p)) if p.len() == 3 => Some([p[0], p[1], p[2]]),
        _ => None,
    };
    set_has_nectar(m, int("HasNectar").unwrap_or(0) != 0);
    set_has_stung(m, int("HasStung").unwrap_or(0) != 0);
    let anger_end = match tag.get("anger_end_time") {
        Some(Tag::Long(v)) => *v,
        _ => -1,
    };
    let b = st(m);
    b.ticks_without_nectar = int("TicksSincePollination").unwrap_or(0);
    b.stay_out_of_hive = int("CannotEnterHiveTicks").unwrap_or(0);
    b.crops_grown = int("CropsGrownSincePollination").unwrap_or(0);
    b.hive = pos("hive_pos");
    b.flower = pos("flower_pos");
    b.anger_end = anger_end;
}

#[cfg(test)]
mod tests {
    use super::sting;
    use crate::mobs::goals::{Cx, Goal};
    use crate::mobs::world::with_test_world;
    use crate::mobs::{Mob, MobEvent, Species, Who, sensor_scan_tests::kind};
    use horizon_core::geometry::Vec3;
    use horizon_core::random::{LegacyRandom, RandomSource};

    fn bee_kind() -> std::sync::Arc<crate::mobs::MobType> {
        let mut kind = kind();
        let k = std::sync::Arc::make_mut(&mut kind);
        k.id = "minecraft:bee".into();
        k.species = Species::Bee;
        k.attack_damage = 2.0;
        kind
    }

    fn bee() -> Mob {
        Mob::new(3, bee_kind(), Vec3::ZERO, 0.0)
    }

    /// `Bee.isTooFarAway`: `TOO_FAR_DISTANCE` is 32 in 1.21.1 (48 in 1.21.2),
    /// so a hive 40 blocks away is already too far.
    #[test]
    fn a_bee_forgets_a_hive_32_blocks_away() {
        let mut m = bee();
        m.position = Vec3::new(0.5, 64.0, 0.5);
        assert!(!super::too_far(&m, [31, 64, 0]));
        assert!(super::too_far(&m, [32, 64, 0]));
        assert!(super::too_far(&m, [40, 64, 0]));
    }

    /// `Bee.registerGoals` (1.21.1) has no `ValidateHiveGoal` or
    /// `ValidateFlowerGoal`; the other goals are still registered.
    #[test]
    fn a_bee_has_no_validate_goals() {
        let mut m = bee();
        super::register(&mut m);
        assert!(!m.ai.goals.has("ValidateHiveGoal"));
        assert!(!m.ai.goals.has("ValidateFlowerGoal"));
        for name in [
            "BeePollinateGoal",
            "BeeGoToHiveGoal",
            "BeeGoToKnownFlowerGoal",
            "BeeGrowCropGoal",
            "BeeWanderGoal",
        ] {
            assert!(m.ai.goals.has(name), "{name} missing");
        }
    }

    /// `Bee`'s constructor draws one cooldown in 1.21.1: the flower
    /// cooldown (20..60). The 1.21.2 validate draws are gone, so the next
    /// draw after it is the second draw of the same stream. (`register`
    /// — called by `Mob::with_random` via `ai::register` — already draws
    /// it; calling `draw_cooldowns` again here would draw a second one.)
    #[test]
    fn a_bee_draws_one_cooldown_when_it_spawns() {
        let seed = 1234;
        let mut m = Mob::with_random(3, bee_kind(), Vec3::ZERO, 0.0, LegacyRandom::new(seed));
        let mut probe = LegacyRandom::new(seed);
        let first = probe.next_int_between_inclusive(20, 60).unwrap();
        let second = probe.next_int_between_inclusive(20, 60).unwrap();
        assert_eq!(super::get(&m).unwrap().flower_cooldown, first);
        assert_eq!(m.random.next_int_between_inclusive(20, 60).unwrap(), second);
    }

    /// `Level.isNight` is `skyDarken >= 4`, which starts at day time 12541
    /// (12542 in the 1.21.2 form), so a bee stays in its hive from 12541.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_stays_in_its_hive_from_day_time_12541() {
        with_test_world(&[], |w, _| {
            for (day_time, stays) in [(12540, false), (12541, true), (23459, true), (23460, false)]
            {
                let mut w = w.clone();
                w.day_time = day_time;
                assert_eq!(super::bees_stay_in_hive(&w), stays, "day_time {day_time}");
            }
        });
    }

    /// `BeePollinateGoal.findNearbyFlower` (1.21.1) is `findNearestBlock`'s
    /// spiral: the y-1 layer is scanned whole before the bee's own layer,
    /// so a flower four blocks away below beats one a block away level.
    /// The 1.21.2 form takes the nearer one by Manhattan distance.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_finds_a_flower_in_vanillas_spiral_order() {
        crate::mobs::world::with_built_test_world(
            &[],
            |world, registry| {
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                let dandelion = registry.default_state("minecraft:dandelion").unwrap();
                world.set(4, 63, 0, dandelion).unwrap();
                world.set(1, 64, 0, dandelion).unwrap();
            },
            |w, _| {
                let mut m = bee();
                m.position = Vec3::new(0.5, 64.0, 0.5);
                let mut goal = super::Pollinate::default();
                assert_eq!(goal.find_flower(&mut m, w), Some([4, 63, 0]));
            },
        );
    }

    /// `BeePollinateGoal.canBeeContinueToUse` (1.21.1): every 20 ticks a
    /// flower that stopped being one is forgotten.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_forgets_a_dead_flower_every_twenty_ticks() {
        for with_flower in [true, false] {
            crate::mobs::world::with_built_test_world(
                &[],
                |world, registry| {
                    world.chunks.insert(
                        (0, 0),
                        std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                    );
                    if with_flower {
                        let dandelion = registry.default_state("minecraft:dandelion").unwrap();
                        world.set(1, 64, 0, dandelion).unwrap();
                    }
                },
                |w, _| {
                    let mut m = bee();
                    m.position = Vec3::new(0.5, 64.0, 0.5);
                    m.age = 20;
                    let b = super::st(&mut m);
                    b.pollinating = true;
                    b.flower = Some([1, 64, 0]);
                    let mut goal = super::Pollinate::default();
                    let mut random = LegacyRandom::new(1);
                    let mut events = Vec::new();
                    let mut cx = Cx {
                        w,
                        lr: &mut random,
                        events: &mut events,
                    };
                    assert_eq!(
                        goal.can_continue(&mut m, &mut cx),
                        with_flower,
                        "flower present {with_flower}"
                    );
                    assert_eq!(
                        super::get(&m).unwrap().flower.is_some(),
                        with_flower,
                        "flower present {with_flower}"
                    );
                },
            );
        }
    }

    /// `BeePollinateGoal.tick` (1.21.1): past 600 ticks the flower is just
    /// forgotten — the bee keeps pollinating until `stop` runs, with no
    /// cooldown drawn. The 1.21.2 form ends pollinating and sets 200.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_forgets_a_flower_after_600_ticks_of_pollinating() {
        with_test_world(&[], |w, _| {
            let mut m = bee();
            m.position = Vec3::new(0.5, 64.0, 0.5);
            let b = super::st(&mut m);
            b.flower = Some([1, 64, 0]);
            b.pollinating = true;
            let mut goal = super::Pollinate::default();
            goal.ticks = 600;
            let mut random = LegacyRandom::new(1);
            let mut events = Vec::new();
            let mut cx = Cx {
                w,
                lr: &mut random,
                events: &mut events,
            };
            goal.tick(&mut m, &mut cx);
            let b = super::get(&m).unwrap();
            assert!(b.flower.is_none());
            assert!(b.pollinating);
            assert_eq!(b.flower_cooldown, 0);
        });
    }

    /// `BeeGoToKnownFlowerGoal` (1.21.1): back to a known flower only after
    /// 2400 ticks without nectar (`TICKS_BEFORE_GOING_TO_KNOWN_FLOWER`),
    /// and only while the flower is still a flower.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_waits_2400_ticks_before_returning_to_a_known_flower() {
        crate::mobs::world::with_built_test_world(
            &[],
            |world, registry| {
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                let dandelion = registry.default_state("minecraft:dandelion").unwrap();
                world.set(3, 64, 0, dandelion).unwrap();
            },
            |w, _| {
                for (ticks, usable) in [(600, false), (2400, false), (2401, true)] {
                    let mut m = bee();
                    m.position = Vec3::new(0.5, 64.0, 0.5);
                    let b = super::st(&mut m);
                    b.flower = Some([3, 64, 0]);
                    b.ticks_without_nectar = ticks;
                    let mut random = LegacyRandom::new(1);
                    let mut events = Vec::new();
                    let mut cx = Cx {
                        w,
                        lr: &mut random,
                        events: &mut events,
                    };
                    let mut goal = super::GoToKnownFlower::default();
                    assert_eq!(
                        goal.can_use(&mut m, &mut cx),
                        usable,
                        "ticks_without_nectar {ticks}"
                    );
                }
            },
        );
    }

    /// `BeeGoToKnownFlowerGoal.tick` (1.21.1): past 600 ticks of travelling
    /// the flower is just forgotten, no cooldown draw.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_forgets_a_flower_after_600_ticks_of_travelling_to_it() {
        with_test_world(&[], |w, _| {
            let mut m = bee();
            m.position = Vec3::new(0.5, 64.0, 0.5);
            let b = super::st(&mut m);
            b.flower = Some([30, 64, 0]);
            let mut goal = super::GoToKnownFlower { travelling: 300 };
            let mut random = LegacyRandom::new(1);
            let mut events = Vec::new();
            let mut cx = Cx {
                w,
                lr: &mut random,
                events: &mut events,
            };
            goal.tick(&mut m, &mut cx);
            assert!(super::get(&m).unwrap().flower.is_none());
        });
    }

    /// `BeeGoToHiveGoal.canBeeUse` (1.21.1) has no too-far gate: a bee with
    /// nectar still sets out for a hive 60 blocks away.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_still_goes_to_a_distant_hive() {
        crate::mobs::world::with_built_test_world(
            &[],
            |world, registry| {
                world.chunks.insert(
                    (3, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(3, 0)),
                );
                let beehive = registry.default_state("minecraft:beehive").unwrap();
                world.set(60, 64, 0, beehive).unwrap();
            },
            |w, _| {
                let mut m = bee();
                m.position = Vec3::new(0.5, 64.0, 0.5);
                let b = super::st(&mut m);
                b.hive = Some([60, 64, 0]);
                super::set_has_nectar(&mut m, true);
                let mut random = LegacyRandom::new(1);
                let mut events = Vec::new();
                let mut cx = Cx {
                    w,
                    lr: &mut random,
                    events: &mut events,
                };
                let mut goal = super::GoToHive::default();
                assert!(goal.can_use(&mut m, &mut cx));
            },
        );
    }

    /// `BeeGoToHiveGoal.tick` (1.21.1): past 600 ticks of travelling the
    /// hive is dropped and blacklisted. The goal ticks every other tick, so
    /// `travelling` 300 is the 600-tick mark (`reduced(600)`).
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_gives_up_on_a_hive_after_600_ticks_of_travelling() {
        with_test_world(&[], |w, _| {
            let mut m = bee();
            m.position = Vec3::new(0.5, 64.0, 0.5);
            let b = super::st(&mut m);
            b.hive = Some([30, 64, 0]);
            let mut goal = super::GoToHive {
                travelling: 300,
                ..Default::default()
            };
            let mut random = LegacyRandom::new(1);
            let mut events = Vec::new();
            let mut cx = Cx {
                w,
                lr: &mut random,
                events: &mut events,
            };
            goal.tick(&mut m, &mut cx);
            let b = super::get(&m).unwrap();
            assert!(b.hive.is_none());
            assert!(b.hive_blacklist.contains(&[30, 64, 0]));
            assert_eq!(b.hive_cooldown, 200);
        });
    }

    /// `BeeGrowCropGoal.tick` (1.21.1): cave vines are bonemealed, not
    /// grown — berries on, no level event 2011, no crop counted.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_grows_cave_vines_without_a_spark() {
        crate::mobs::world::with_built_test_world(
            &[],
            |world, registry| {
                let vines = registry.default_state("minecraft:cave_vines").unwrap();
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                world.set(0, 63, 0, vines).unwrap();
            },
            |w, _| {
                let mut m = bee();
                m.position = Vec3::new(0.5, 64.0, 0.5);
                let mut random = LegacyRandom::new(1);
                let mut events = Vec::new();
                // The goal grows on a 1-in-reduced(30) roll.
                for _ in 0..1000 {
                    if !events.is_empty() {
                        break;
                    }
                    let mut cx = Cx {
                        w,
                        lr: &mut random,
                        events: &mut events,
                    };
                    super::GrowCrop.tick(&mut m, &mut cx);
                }
                assert!(
                    matches!(
                        events[..],
                        [MobEvent::SetBlock {
                            pos: [0, 63, 0],
                            ..
                        }]
                    ),
                    "{events:?}"
                );
                assert_eq!(super::get(&m).map_or(0, |b| b.crops_grown), 0);
            },
        );
    }

    /// `BeeWanderGoal.findPos` (1.21.1): a valid hive 23 blocks away is far
    /// enough to head back to (the threshold is 22), a hive 21 away is not.
    /// The bee faces -x, away from both hives, so only the far hive turns
    /// it around; the seed loop keeps one unlucky random draw from
    /// deciding it.
    #[test]
    #[ignore] // Needs prepared 1.21.1 resources; runs on CI.
    fn a_bee_wanders_back_to_a_hive_22_blocks_away() {
        use crate::containers::BlockEntity;
        crate::mobs::world::with_built_test_world(
            &[],
            |world, _| {
                world
                    .block_entities
                    .insert((23, 64, 0), BlockEntity::Beehive(Box::default()));
                world
                    .block_entities
                    .insert((21, 64, 0), BlockEntity::Beehive(Box::default()));
            },
            |w, _| {
                let mut towards = 0;
                let mut away = 0;
                for id in 3..30u32 {
                    for (hx, far) in [(23, true), (21, false)] {
                        let mut m = Mob::new(
                            id,
                            bee_kind(),
                            Vec3::new(0.5, 64.0, 0.5),
                            std::f32::consts::FRAC_PI_2,
                        );
                        super::register(&mut m);
                        let b = super::st(&mut m);
                        b.hive = Some([hx, 64, 0]);
                        let mut random = LegacyRandom::new(1);
                        let mut events = Vec::new();
                        let mut cx = Cx {
                            w,
                            lr: &mut random,
                            events: &mut events,
                        };
                        super::Wander.start(&mut m, &mut cx);
                        if let Some(target) = m.ai.nav.path.as_ref().map(|p| p.target) {
                            if far {
                                assert!(target[0] >= 0, "hive at 23: target {target:?}");
                                if target[0] > 0 {
                                    towards += 1;
                                }
                            } else {
                                assert!(target[0] <= 0, "hive at 21: target {target:?}");
                                if target[0] < 0 {
                                    away += 1;
                                }
                            }
                        }
                    }
                }
                assert!(towards > 0, "no bee headed back to the far hive");
                assert!(away > 0, "no bee strolled away from the near hive");
            },
        );
    }

    /// `NeutralMob.updatePersistentAnger`: anger at the player ends on
    /// Peaceful, as for a creative or spectator player (#11377).
    #[test]
    fn peaceful_ends_a_bees_anger_at_the_player() {
        with_test_world(&[], |w, _| {
            for (difficulty, still_angry) in [(2, true), (0, false)] {
                let mut w = w.clone();
                w.player = Some(crate::mobs::world::test_player(Vec3::new(1.0, 0.0, 0.0)));
                w.difficulty =
                    crate::mobs::spawning::LocalDifficulty::new(difficulty, 18000, 0, 0.0);
                let mut m = bee();
                let b = super::st(&mut m);
                b.angry_at = Some(Who::Player);
                b.anger_end = w.game_time + 400;
                super::update_persistent_anger(&mut m, &w);
                let angry = super::get(&m).is_some_and(|b| b.angry_at.is_some());
                assert_eq!(angry, still_angry, "difficulty {difficulty}");
            }
        });
    }

    /// `BeeGrowCropGoal.tick`: level event 2011 (data 15) comes before the
    /// crop's new state (#11377).
    #[test]
    fn a_bee_sparks_a_crop_before_growing_it() {
        use crate::mobs::goals::Goal;
        crate::mobs::world::with_built_test_world(
            &[],
            |world, registry| {
                let wheat = registry.default_state("minecraft:wheat").unwrap();
                world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(crate::chunk::Chunk::empty(0, 0)),
                );
                world.set(0, 63, 0, wheat).unwrap();
            },
            |w, _| {
                let mut m = bee();
                m.position = Vec3::new(0.5, 64.0, 0.5);
                let mut random = LegacyRandom::new(1);
                let mut events = Vec::new();
                // The goal grows on a 1-in-reduced(30) roll.
                for _ in 0..1000 {
                    if !events.is_empty() {
                        break;
                    }
                    let mut cx = Cx {
                        w,
                        lr: &mut random,
                        events: &mut events,
                    };
                    super::GrowCrop.tick(&mut m, &mut cx);
                }
                assert!(
                    matches!(
                        events[..],
                        [
                            MobEvent::LevelEvent {
                                id: 2011,
                                pos: [0, 63, 0],
                                data: 15
                            },
                            MobEvent::SetBlock {
                                pos: [0, 63, 0],
                                ..
                            }
                        ]
                    ),
                    "{events:?}"
                );
            },
        );
    }

    /// `Bee.doHurtTarget` on Normal: a mob is poisoned for 10 seconds (200 ticks).
    #[test]
    fn a_bee_sting_poisons_a_mob_for_ten_seconds_on_normal() {
        with_test_world(&[], |w, _| {
            let mut m = bee();
            let mut events = Vec::new();
            let mut random = LegacyRandom::new(1);
            let mut cx = Cx {
                w,
                lr: &mut random,
                events: &mut events,
            };
            sting(&mut m, Who::Mob(9), &mut cx);
            assert!(events.iter().any(|e| matches!(
                e,
                MobEvent::AttackMobWithEffect {
                    target: 9,
                    effect: "minecraft:poison",
                    ticks: 200,
                    amplifier: 0,
                    ..
                }
            )));
        });
    }

    /// `NeutralMob.isAngryAtAllPlayers`: with `universal_anger` on and no
    /// persistent anger target left, a bee still angry at the player targets
    /// them; with the rule off it targets no one.
    #[test]
    fn universal_anger_lets_an_angry_bee_pick_the_player() {
        with_test_world(&[], |w, _| {
            for rule in [false, true] {
                let mut w = w.clone();
                w.player = Some(crate::mobs::world::test_player(Vec3::new(1.0, 0.0, 0.0)));
                w.universal_anger = rule;
                let mut m = bee();
                let b = super::st(&mut m);
                b.angry_at = None;
                b.anger_end = w.game_time + 400;
                m.ai.goals.add(1, super::BecomeAngryTarget::new());
                let mut random = LegacyRandom::new(1);
                let mut events = Vec::new();
                let mut cx = Cx {
                    w: &w,
                    lr: &mut random,
                    events: &mut events,
                };
                let mut goals = std::mem::take(&mut m.ai.goals);
                for _ in 0..200 {
                    goals.tick(&mut m, &mut cx);
                }
                let targeted = m.ai.target == Some(Who::Player);
                m.ai.goals = goals;
                assert_eq!(targeted, rule, "universal_anger {rule}");
            }
        });
    }
}
