//! `EntityModel.setupAnim` ports for the animals and monsters whose models
//! have no species file of their own (goat, polar bear, panda, llama, turtle,
//! strider, snow golem, silverfish, endermite, parrot, bee, bat, armadillo,
//! axolotl, frog, rabbit, fox). Each reads the render-state values vanilla's
//! renderer extracts, as plain structs so the differential harness can set
//! them directly; `from_mob` adapters fill them from what a `Mob` tracks.
use super::{
    Mob, Species,
    anim::{Poses, State, quadruped},
    keyframes::{Animation, AnimationState},
};
use horizon_core::geometry::trig::Mth;
use std::{collections::HashMap, f64::consts::PI};

pub type Animations = HashMap<String, Animation>;
const FPI: f32 = PI as f32;
/// `(float) (Math.PI / n)` and friends, evaluated in double like Java.
fn rad(v: f64) -> f32 {
    v as f32
}
fn lerp(a: f32, p: f32, q: f32) -> f32 {
    p + a * (q - p)
}
/// `Mth.rotLerpRad`.
fn rot_lerp_rad(a: f32, from: f32, to: f32) -> f32 {
    let mut diff = to - from;
    while diff < -FPI {
        diff += rad(PI * 2.0);
    }
    while diff >= FPI {
        diff -= rad(PI * 2.0);
    }
    from + a * diff
}
fn head_look(p: &mut Poses, s: &State) {
    p.xrot("head", s.x_rot.to_radians());
    p.yrot("head", s.y_rot.to_radians());
}
/// `KeyframeAnimation.apply(AnimationState, ageInTicks)`.
fn run(animations: &Animations, name: &str, state: &AnimationState, s: &State, p: &mut Poses) {
    if let (Some(ms), Some(a)) = (state.millis(s.age), animations.get(name)) {
        a.apply(ms, 1.0, p);
    }
}
fn walk(animations: &Animations, name: &str, s: &State, factor: f32, scale: f32, p: &mut Poses) {
    if let Some(a) = animations.get(name) {
        a.apply_walk(s.pos, s.speed, factor, scale, p);
    }
}
fn adds(p: &mut Poses, part: &str, i: usize, v: f32) {
    p.get(part)[i] += v;
}

// ---- goat -----------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct Goat {
    pub left_horn: bool,
    pub right_horn: bool,
    pub ramming_x_head_rot: f32,
}
impl Goat {
    pub fn from_mob(m: &Mob) -> Self {
        Self {
            left_horn: !m.extra.lost_horns[0],
            right_horn: !m.extra.lost_horns[1],
            ramming_x_head_rot: super::goat::ramming_x_head_rot(m),
        }
    }
}
/// `GoatModel.setupAnim`: 1.21.1 has no baby head tilt.
/// 1.21.2 scales and translates the baby head with `BABY_TRANSFORMER`
/// (no rotation either); the `PI / 8` tilt was a 26.3 leftover.
pub fn goat(p: &mut Poses, s: &State, g: &Goat) {
    quadruped(p, s);
    p.visible("left_horn", g.left_horn);
    p.visible("right_horn", g.right_horn);
    if g.ramming_x_head_rot != 0.0 {
        p.xrot("head", g.ramming_x_head_rot);
    }
}

// ---- polar bear -----------------------------------------------------------
/// `PolarBearModel.setupAnim`: 1.21.1 has no `ageScale` anywhere in this
/// method — the body and the front legs rise by the full `stand^2` amounts
/// for cubs and adults alike, and only the head branches on `young`
/// (cub `10 - 19 * stand^2` / `-16 + 9 * stand^2`, adult
/// `10 - 24 * stand^2` / `-16 + 13 * stand^2`). 1.21.2 multiplies the body
/// and leg rises by `ageScale` and the head by a further `4 / 9` for cubs.
pub fn polar_bear(p: &mut Poses, s: &State, stand_scale: f32) {
    quadruped(p, s);
    let stand = stand_scale * stand_scale;
    adds(p, "body", 3, -(stand * FPI * 0.35));
    adds(p, "body", 1, stand * 2.0);
    adds(p, "right_front_leg", 1, -(stand * 20.0));
    adds(p, "right_front_leg", 2, stand * 4.0);
    adds(p, "right_front_leg", 3, -(stand * FPI * 0.45));
    let (y, z) = {
        let r = p.get("right_front_leg");
        (r[1], r[2])
    };
    let l = p.get("left_front_leg");
    l[1] = y;
    l[2] = z;
    l[3] -= stand * FPI * 0.45;
    let (head_y, head_z) = if s.baby { (19.0, 9.0) } else { (24.0, 13.0) };
    adds(p, "head", 1, -(stand * head_y));
    adds(p, "head", 2, stand * head_z);
    adds(p, "head", 3, stand * FPI * 0.15);
}

// ---- panda ----------------------------------------------------------------
#[derive(Clone, Copy, Debug, Default)]
pub struct Panda {
    pub unhappy: bool,
    pub sneezing: bool,
    pub sneeze_time: i32,
    pub eating: bool,
    pub scared: bool,
    pub sit_amount: f32,
    pub lie_on_back_amount: f32,
    pub roll_amount: f32,
}
/// `PandaModel` / `BabyPandaModel.setupAnim`.
pub fn panda(p: &mut Poses, s: &State, st: &Panda) {
    quadruped(p, s);
    let age = s.age;
    if st.unhappy {
        p.yrot("head", 0.35 * (0.6 * age).msin());
        p.zrot("head", 0.35 * (0.6 * age).msin());
        p.xrot("right_front_leg", -0.75 * (0.3 * age).msin());
        p.xrot("left_front_leg", 0.75 * (0.3 * age).msin());
    } else {
        p.zrot("head", 0.0);
    }
    if st.sneezing {
        if st.sneeze_time < 15 {
            p.xrot("head", rad(-PI / 4.0) * st.sneeze_time as f32 / 14.0);
        } else if st.sneeze_time < 20 {
            let pos = ((st.sneeze_time - 15) / 5) as f32;
            p.xrot("head", rad(-PI / 4.0) + rad(PI / 4.0) * pos);
        }
    }
    if st.sit_amount > 0.0 {
        let a = st.sit_amount;
        if s.baby {
            let x = rot_lerp_rad(a, p.get("body")[3], rad(PI / 18.0));
            p.xrot("body", x);
            let v = lerp(a, p.get("body")[2], -1.5);
            p.get("body")[2] = v;
            let v = lerp(a, p.get("head")[2], -11.5);
            p.get("head")[2] = v;
            let v = lerp(a, p.get("head")[1], 17.5);
            p.get("head")[1] = v;
            for (part, z) in [
                ("right_front_leg", -5.0),
                ("left_front_leg", -5.0),
                ("right_hind_leg", 3.0),
                ("left_hind_leg", 3.0),
            ] {
                let v = lerp(a, p.get(part)[2], z);
                p.get(part)[2] = v;
            }
        } else {
            let x = rot_lerp_rad(a, p.get("body")[3], 1.740_796_3);
            p.xrot("body", x);
            let x = rot_lerp_rad(a, p.get("head")[3], rad(PI / 2.0));
            p.xrot("head", x);
        }
        p.zrot("right_front_leg", -0.270_796_42);
        p.zrot("left_front_leg", 0.270_796_42);
        p.zrot("right_hind_leg", 0.570_796_4);
        p.zrot("left_hind_leg", -0.570_796_4);
        if st.eating {
            p.xrot("head", rad(PI / 2.0) + 0.2 * (age * 0.6).msin());
            p.xrot("right_front_leg", -0.4 - 0.2 * (age * 0.6).msin());
            p.xrot("left_front_leg", -0.4 - 0.2 * (age * 0.6).msin());
        }
        if st.scared {
            p.xrot("head", 2.170_796_4);
            p.xrot("right_front_leg", -0.9);
            p.xrot("left_front_leg", -0.9);
        }
    } else {
        for leg in [
            "right_hind_leg",
            "left_hind_leg",
            "right_front_leg",
            "left_front_leg",
        ] {
            p.zrot(leg, 0.0);
        }
    }
    if st.lie_on_back_amount > 0.0 {
        p.xrot("right_hind_leg", -0.6 * (age * 0.15).msin());
        p.xrot("left_hind_leg", 0.6 * (age * 0.15).msin());
        p.xrot("right_front_leg", 0.3 * (age * 0.25).msin());
        p.xrot("left_front_leg", -0.3 * (age * 0.25).msin());
        let x = rot_lerp_rad(st.lie_on_back_amount, p.get("head")[3], rad(PI / 2.0));
        p.xrot("head", x);
    }
    if st.roll_amount > 0.0 {
        let x = rot_lerp_rad(st.roll_amount, p.get("head")[3], 2.056_194_5);
        p.xrot("head", x);
        p.xrot("right_hind_leg", -0.5 * (age * 0.5).msin());
        p.xrot("left_hind_leg", 0.5 * (age * 0.5).msin());
        p.xrot("right_front_leg", 0.5 * (age * 0.5).msin());
        p.xrot("left_front_leg", -0.5 * (age * 0.5).msin());
    }
}

// ---- llama ----------------------------------------------------------------
/// `LlamaModel.setupAnim`.
pub fn llama(p: &mut Poses, s: &State, has_chest: bool) {
    quadruped(p, s);
    p.visible("right_chest", has_chest);
    p.visible("left_chest", has_chest);
}

// ---- turtle ---------------------------------------------------------------
#[derive(Clone, Copy, Debug, Default)]
pub struct Turtle {
    pub on_land: bool,
    pub laying_egg: bool,
    pub has_egg: bool,
}
/// `TurtleModel.setupAnim` (1.21.1): on land every leg's `xRot` is 0 —
/// the 1.21.2 form leaves `QuadrupedModel`'s 1.4 swing on them — the swim
/// pose zeroes the front legs' `xRot`, and an egg drops the whole model
/// 0.08 blocks (`root.y` −1.28) instead of the 1.21.2 `root.y` −1.
pub fn turtle(p: &mut Poses, s: &State, t: &Turtle) {
    quadruped(p, s);
    let (pos, speed) = (s.pos, s.speed);
    if t.on_land {
        let lay = if t.laying_egg { 4.0 } else { 1.0 };
        let amp = if t.laying_egg { 2.0 } else { 1.0 };
        let swing = pos * 5.0;
        let front = (lay * swing).mcos();
        let hind = swing.mcos();
        p.yrot("right_front_leg", -front * 8.0 * speed * amp);
        p.yrot("left_front_leg", front * 8.0 * speed * amp);
        p.yrot("right_hind_leg", -hind * 3.0 * speed);
        p.yrot("left_hind_leg", hind * 3.0 * speed);
        // 1.21.1, unlike 1.21.2, holds every leg still on land: the land
        // branch zeroes the hind legs' `xRot` and the front legs' `zRot`,
        // and the front legs' `xRot` is 0 from the swim pose above it —
        // which never runs here, so zero it too.
        p.xrot("right_hind_leg", 0.0);
        p.xrot("left_hind_leg", 0.0);
        p.xrot("right_front_leg", 0.0);
        p.xrot("left_front_leg", 0.0);
        p.zrot("right_front_leg", 0.0);
        p.zrot("left_front_leg", 0.0);
    } else {
        let scale = 0.5 * speed;
        let swing = (pos * 0.6662 * 0.6).mcos() * scale;
        p.xrot("right_hind_leg", swing);
        p.xrot("left_hind_leg", -swing);
        p.zrot("right_front_leg", -swing);
        p.zrot("left_front_leg", swing);
        // 1.21.1 zeroes the front legs' `xRot` in the swim pose; 1.21.2
        // leaves `QuadrupedModel`'s 1.4 swing on them.
        p.xrot("right_front_leg", 0.0);
        p.xrot("left_front_leg", 0.0);
    }
    // 1.21.1: `eggBelly.visible = !young && hasEgg`, assigned always.
    p.visible("egg_belly", !s.baby && t.has_egg);
    if !s.baby && t.has_egg {
        // 1.21.1 `renderToBuffer` translates the whole model down 0.08
        // blocks (1.28 model units) when the egg belly shows, not the
        // 1.21.2 `root.y -= 1` in `setupAnim`.
        adds(p, "root", 1, -1.28);
    }
}

// ---- strider --------------------------------------------------------------
/// `StriderModel.animateBristle` with the rotation axis the model adds to.
fn bristles(p: &mut Poses, age: f32, flow: f32, parts: [&str; 3], axis: usize) {
    adds(p, parts[0], axis, flow * 0.6);
    adds(p, parts[1], axis, flow * 1.2);
    adds(p, parts[2], axis, flow * 1.3);
    adds(p, parts[0], axis, 0.1 * (age * 0.4).msin());
    adds(p, parts[1], axis, 0.1 * (age * 0.2).msin());
    adds(p, parts[2], axis, 0.05 * (age * -0.4).msin());
}
/// `StriderModel.setupAnim` (1.21.1): one form for every age — there is
/// no baby branch, no `BabyStriderModel` / `AdultStriderModel` in 1.21.1
/// or 1.21.2, and no `bristle0/1/2` parts. A baby strider's small size
/// comes from `StriderRenderer.scale` (`getAgeScale()`, 0.5), not from
/// this method, so it animates the same six bristles at the same heights
/// as an adult.
pub fn strider(p: &mut Poses, s: &State, ridden: bool) {
    let pos = s.pos;
    let speed = s.speed.min(0.25);
    if !ridden {
        p.xrot("body", s.x_rot.to_radians());
        p.yrot("body", s.y_rot.to_radians());
    } else {
        p.xrot("body", 0.0);
        p.yrot("body", 0.0);
    }
    p.zrot("body", 0.1 * (pos * 1.5).msin() * 4.0 * speed);
    p.xrot("left_leg", (pos * 1.5 * 0.5).msin() * 2.0 * speed);
    p.xrot("right_leg", (pos * 1.5 * 0.5 + FPI).msin() * 2.0 * speed);
    p.zrot(
        "left_leg",
        rad(PI / 18.0) * (pos * 1.5 * 0.5).mcos() * speed,
    );
    p.zrot(
        "right_leg",
        rad(PI / 18.0) * (pos * 1.5 * 0.5 + FPI).mcos() * speed,
    );
    let flow = (pos * 1.5 + FPI).mcos() * speed;
    p.zrot("right_bottom_bristle", -1.221_730_5);
    p.zrot("right_middle_bristle", -1.134_464);
    p.zrot("right_top_bristle", -0.872_664_63);
    p.zrot("left_top_bristle", 0.872_664_63);
    p.zrot("left_middle_bristle", 1.134_464);
    p.zrot("left_bottom_bristle", 1.221_730_5);
    bristles(
        p,
        s.age,
        flow,
        [
            "right_top_bristle",
            "right_middle_bristle",
            "right_bottom_bristle",
        ],
        5,
    );
    bristles(
        p,
        s.age,
        flow,
        [
            "left_top_bristle",
            "left_middle_bristle",
            "left_bottom_bristle",
        ],
        5,
    );
    p.get("body")[1] = 2.0;
    p.get("body")[1] -= 2.0 * (pos * 1.5).mcos() * 2.0 * speed;
    p.get("left_leg")[1] = 8.0 + 2.0 * (pos * 1.5 * 0.5 + FPI).msin() * 2.0 * speed;
    p.get("right_leg")[1] = 8.0 + 2.0 * (pos * 1.5 * 0.5).msin() * 2.0 * speed;
}

// ---- snow golem -----------------------------------------------------------
/// `SnowGolemModel.setupAnim`.
pub fn snow_golem(p: &mut Poses, s: &State) {
    p.yrot("head", s.y_rot * rad(PI / 180.0));
    p.xrot("head", s.x_rot * rad(PI / 180.0));
    let y = s.y_rot * rad(PI / 180.0) * 0.25;
    p.yrot("upper_body", y);
    let (sin, cos) = (y.msin(), y.mcos());
    p.yrot("left_arm", y);
    p.yrot("right_arm", y + FPI);
    p.get("left_arm")[0] = cos * 5.0;
    p.get("left_arm")[2] = -sin * 5.0;
    p.get("right_arm")[0] = -cos * 5.0;
    p.get("right_arm")[2] = sin * 5.0;
}

// ---- silverfish and endermite ---------------------------------------------
/// `SilverfishModel.setupAnim`.
pub fn silverfish(p: &mut Poses, s: &State) {
    let mut ys = [0.0f32; 7];
    let mut xs = [0.0f32; 7];
    for i in 0..7usize {
        let d = (i as i32 - 2).abs();
        let phase = s.age * 0.9 + i as f32 * 0.15 * FPI;
        ys[i] = phase.mcos() * FPI * 0.05 * (1 + d) as f32;
        xs[i] = phase.msin() * FPI * 0.2 * d as f32;
        let name = format!("segment{i}");
        p.yrot(&name, ys[i]);
        p.get(&name)[0] = xs[i];
    }
    p.yrot("layer0", ys[2]);
    p.yrot("layer1", ys[4]);
    p.get("layer1")[0] = xs[4];
    p.yrot("layer2", ys[1]);
    p.get("layer2")[0] = xs[1];
}
/// `EndermiteModel.setupAnim`.
pub fn endermite(p: &mut Poses, s: &State) {
    for i in 0..4usize {
        let d = (i as i32 - 2).abs();
        let phase = s.age * 0.9 + i as f32 * 0.15 * FPI;
        let name = format!("segment{i}");
        p.yrot(&name, phase.mcos() * FPI * 0.01 * (1 + d) as f32);
        p.get(&name)[0] = phase.msin() * FPI * 0.1 * d as f32;
    }
}

// ---- parrot ---------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ParrotPose {
    #[default]
    Standing,
    Flying,
    OnShoulder,
    Sitting,
    Party,
}
/// `ParrotModel.setupAnim`, 1.21.1 form: `prepare` runs every frame and
/// sets the rest pose absolutely (1.21.2 baked it into the layer, so the
/// 1.21.1 layer carries none of it), with a per-pose arm: flying folds
/// the legs (`+0.6981317`), party splays them (`zRot ∓0.34906584`), and
/// sitting tucks the wings (`zRot ∓0.0873`) and folds the legs
/// (`xRot += PI / 2`, `y += 1.9`); the party dances to the integer
/// `tickCount`, not the fractional `ageInTicks` 1.21.2 uses; sitting sets
/// the tail to `1.5388988` absolutely and skips the flutter entirely, and
/// flying never walks the legs.
pub fn parrot(p: &mut Poses, s: &State, pose: ParrotPose, flap_angle: f32) {
    use ParrotPose as P;
    // `ParrotModel.prepare`'s base resets, absolute.
    p.xrot("feather", -0.2214);
    p.xrot("body", 0.4937);
    p.xrot("left_wing", -0.6981);
    p.yrot("left_wing", -FPI);
    p.xrot("right_wing", -0.6981);
    p.yrot("right_wing", -FPI);
    p.xrot("left_leg", -0.0299);
    p.xrot("right_leg", -0.0299);
    p.get("left_leg")[1] = 22.0;
    p.get("right_leg")[1] = 22.0;
    if pose == P::Sitting {
        // `prepare`'s sitting arm: the head, tail, body and wings rise
        // 1.9 (their layer defaults are 15.69 / 21.07 / 16.5 / 16.94, so
        // the absolutes are 17.59 / 22.97 / 18.4 / 18.84); the tail's
        // angle is absolute, the wings tuck (`zRot ∓0.0873`) and the legs
        // fold (`xRot += PI / 2`, `y += 1.9`). No flutter, no leg walk.
        adds(p, "head", 1, 1.9);
        p.xrot("tail", 1.538_898_8);
        adds(p, "tail", 1, 1.9);
        adds(p, "body", 1, 1.9);
        adds(p, "left_wing", 1, 1.9);
        adds(p, "right_wing", 1, 1.9);
        p.zrot("left_wing", -0.0873);
        p.zrot("right_wing", 0.0873);
        adds(p, "left_leg", 1, 1.9);
        adds(p, "right_leg", 1, 1.9);
        adds(p, "left_leg", 3, FPI / 2.0);
        adds(p, "right_leg", 3, FPI / 2.0);
    }
    if pose == P::Flying {
        // `prepare`'s flying arm: the legs fold up (`+0.6981317`).
        adds(p, "left_leg", 3, 0.698_131_7);
        adds(p, "right_leg", 3, 0.698_131_7);
    }
    if pose == P::Party {
        // `prepare`'s party arm: the legs splay (`zRot ∓0.34906584`).
        p.zrot("left_leg", -0.349_065_84);
        p.zrot("right_leg", 0.349_065_84);
    }
    head_look(p, s);
    let flutter = |p: &mut Poses| {
        let bob = flap_angle * 0.3;
        adds(p, "head", 1, bob);
        p.xrot("tail", 1.015 + (s.pos * 0.6662).mcos() * 0.3 * s.speed);
        adds(p, "tail", 1, bob);
        adds(p, "body", 1, bob);
        p.zrot("left_wing", -0.0873 - flap_angle);
        adds(p, "left_wing", 1, bob);
        p.zrot("right_wing", 0.0873 + flap_angle);
        adds(p, "right_wing", 1, bob);
        adds(p, "left_leg", 1, bob);
        adds(p, "right_leg", 1, bob);
    };
    match pose {
        P::Standing => {
            adds(p, "left_leg", 3, (s.pos * 0.6662).mcos() * 1.4 * s.speed);
            adds(
                p,
                "right_leg",
                3,
                (s.pos * 0.6662 + FPI).mcos() * 1.4 * s.speed,
            );
            flutter(p);
        }
        P::Flying | P::OnShoulder => flutter(p),
        P::Sitting => {}
        P::Party => {
            let tick = s.age.floor();
            let (x, y) = (tick.mcos(), tick.msin());
            adds(p, "head", 0, x);
            adds(p, "head", 1, y);
            p.xrot("head", 0.0);
            p.yrot("head", 0.0);
            p.zrot("head", tick.msin() * 0.4);
            adds(p, "body", 0, x);
            adds(p, "body", 1, y);
            p.zrot("left_wing", -0.0873 - flap_angle);
            adds(p, "left_wing", 0, x);
            adds(p, "left_wing", 1, y);
            p.zrot("right_wing", 0.0873 + flap_angle);
            adds(p, "right_wing", 0, x);
            adds(p, "right_wing", 1, y);
            adds(p, "tail", 0, x);
            adds(p, "tail", 1, y);
        }
    }
}

// ---- bee ------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct Bee {
    pub has_stinger: bool,
    pub on_ground: bool,
    pub angry: bool,
    pub roll_amount: f32,
}
/// `BeeModel.setupAnim` (1.21.1): the antennae sway for cubs and adults
/// alike — neither 1.21.1 nor 1.21.2 guards them on `isBaby` (there is no
/// `BabyBeeModel` / `AdultBeeModel` in either version).
pub fn bee(p: &mut Poses, s: &State, b: &Bee) {
    p.visible("stinger", b.has_stinger);
    let age = s.age;
    if !b.on_ground {
        let speed = age * 120.32113 * rad(PI / 180.0);
        p.yrot("right_wing", 0.0);
        p.zrot("right_wing", speed.mcos() * FPI * 0.15);
        let (x, y, z) = {
            let r = p.get("right_wing");
            (r[3], r[4], r[5])
        };
        p.xrot("left_wing", x);
        p.yrot("left_wing", y);
        p.zrot("left_wing", -z);
        p.xrot("front_legs", rad(PI / 4.0));
        p.xrot("middle_legs", rad(PI / 4.0));
        p.xrot("back_legs", rad(PI / 4.0));
    }
    if !b.angry && !b.on_ground {
        let speed = (age * 0.18).mcos();
        p.xrot("bone", 0.1 + speed * FPI * 0.025);
        adds(p, "bone", 1, -((age * 0.18).mcos() * 0.9));
        p.xrot("front_legs", -speed * FPI * 0.1 + rad(PI / 8.0));
        p.xrot("back_legs", -speed * FPI * 0.05 + rad(PI / 4.0));
        p.xrot("left_antenna", speed * FPI * 0.03);
        p.xrot("right_antenna", speed * FPI * 0.03);
    }
    if b.roll_amount > 0.0 {
        let x = rot_lerp_rad(b.roll_amount, p.get("bone")[3], 3.091_592_8);
        p.xrot("bone", x);
    }
}

// ---- bat ------------------------------------------------------------------
/// `BatModel.setupAnim`.
pub fn bat(
    p: &mut Poses,
    s: &State,
    resting: bool,
    fly: &AnimationState,
    rest: &AnimationState,
    a: &Animations,
) {
    if resting {
        p.yrot("head", s.y_rot * rad(PI / 180.0));
    }
    run(a, "BatAnimation.BAT_FLYING", fly, s, p);
    run(a, "BatAnimation.BAT_RESTING", rest, s, p);
}

// ---- armadillo ------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct Armadillo {
    pub hiding_in_shell: bool,
    pub roll_out: AnimationState,
    pub roll_up: AnimationState,
    pub peek: AnimationState,
}
/// `ArmadilloModel.setupAnim`: 1.21.1 and 1.21.2 both animate the walk,
/// roll-out, roll-up and peek from `ArmadilloAnimation` for cubs and
/// adults alike — there is no `BabyArmadilloAnimation` in either version.
pub fn armadillo(p: &mut Poses, s: &State, st: &Armadillo, a: &Animations) {
    if st.hiding_in_shell {
        p.skip_draw("body");
        p.visible("left_hind_leg", false);
        p.visible("right_hind_leg", false);
        p.visible("tail", false);
    } else {
        p.visible("cube", false);
        p.xrot("head", s.x_rot.clamp(-22.5, 25.0) * rad(PI / 180.0));
        p.yrot("head", s.y_rot.clamp(-32.5, 32.5) * rad(PI / 180.0));
        walk(a, "ArmadilloAnimation.ARMADILLO_WALK", s, 16.5, 2.5, p);
    }
    run(
        a,
        "ArmadilloAnimation.ARMADILLO_ROLL_OUT",
        &st.roll_out,
        s,
        p,
    );
    run(a, "ArmadilloAnimation.ARMADILLO_ROLL_UP", &st.roll_up, s, p);
    run(a, "ArmadilloAnimation.ARMADILLO_PEEK", &st.peek, s, p);
}

// ---- axolotl --------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct Axolotl {
    pub playing_dead: f32,
    pub in_water: f32,
    pub on_ground: f32,
    pub moving: f32,
    pub swim: AnimationState,
    pub walk: AnimationState,
    pub idle_on_ground: AnimationState,
    pub idle_underwater_on_ground: AnimationState,
    pub idle_underwater: AnimationState,
    pub play_dead: AnimationState,
}
/// `AdultAxolotlModel` / `BabyAxolotlModel.setupAnim`.
pub fn axolotl(p: &mut Poses, s: &State, x: &Axolotl, a: &Animations) {
    if s.baby {
        if x.walk.started.is_some() {
            walk(
                a,
                "BabyAxolotlAnimation.AXOLOTL_WALK_FLOOR",
                s,
                15.0,
                30.0,
                p,
            );
        }
        run(a, "BabyAxolotlAnimation.BABY_AXOLOTL_SWIM", &x.swim, s, p);
        run(
            a,
            "BabyAxolotlAnimation.WALK_FLOOR_UNDERWATER",
            // The model reads `walkAnimationState` again here, not the
            // underwater state the renderer also copies.
            &x.walk,
            s,
            p,
        );
        run(
            a,
            "BabyAxolotlAnimation.BABY_AXOLOTL_IDLE_FLOOR",
            &x.idle_on_ground,
            s,
            p,
        );
        run(
            a,
            "BabyAxolotlAnimation.IDLE_UNDERWATER",
            &x.idle_underwater,
            s,
            p,
        );
        run(
            a,
            "BabyAxolotlAnimation.IDLE_FLOOR_UNDERWATER",
            &x.idle_underwater_on_ground,
            s,
            p,
        );
        run(
            a,
            "BabyAxolotlAnimation.BABY_AXOLOTL_PLAY_DEAD",
            &x.play_dead,
            s,
            p,
        );
        return;
    }
    let not_moving = 1.0 - x.moving;
    let mirrored = 1.0 - x.on_ground.min(x.moving);
    adds(p, "body", 4, s.y_rot * rad(PI / 180.0));
    axolotl_swim(p, s.age, s.x_rot, x.moving.min(x.in_water));
    axolotl_hover(p, s.age, not_moving.min(x.in_water));
    axolotl_crawl(p, s.age, x.moving.min(x.on_ground));
    axolotl_lay(p, s.age, not_moving.min(x.on_ground));
    axolotl_dead(p, x.playing_dead);
    if mirrored > 1.0e-5 {
        let l_hind = [
            p.get("left_hind_leg")[3],
            p.get("left_hind_leg")[4],
            p.get("left_hind_leg")[5],
        ];
        let l_front = [
            p.get("left_front_leg")[3],
            p.get("left_front_leg")[4],
            p.get("left_front_leg")[5],
        ];
        for (part, l) in [("right_hind_leg", l_hind), ("right_front_leg", l_front)] {
            let r = p.get(part);
            r[3] += l[0] * mirrored;
            r[4] += -l[1] * mirrored;
            r[5] += -l[2] * mirrored;
        }
    }
}
fn axolotl_lay(p: &mut Poses, age: f32, factor: f32) {
    if factor <= 1.0e-5 {
        return;
    }
    let sway = age * 0.09;
    let sine = sway.msin();
    let cosine = sway.mcos();
    let movement = sine * sine - 2.0 * sine;
    let movement2 = cosine * cosine - 3.0 * sine;
    adds(p, "head", 3, -0.09 * movement * factor);
    adds(p, "head", 5, -0.2 * factor);
    adds(p, "tail", 4, (-0.1 + 0.1 * movement) * factor);
    let gill = (0.6 + 0.05 * movement2) * factor;
    adds(p, "top_gills", 3, gill);
    adds(p, "left_gills", 4, -gill);
    adds(p, "right_gills", 4, gill);
    adds(p, "left_hind_leg", 3, 1.1 * factor);
    adds(p, "left_hind_leg", 4, 1.0 * factor);
    adds(p, "left_front_leg", 3, 0.8 * factor);
    adds(p, "left_front_leg", 4, 2.3 * factor);
    adds(p, "left_front_leg", 5, -0.5 * factor);
}
fn axolotl_crawl(p: &mut Poses, age: f32, factor: f32) {
    if factor <= 1.0e-5 {
        return;
    }
    let sway = age * 0.11;
    let cosine = sway.mcos();
    let hind_y = (cosine * cosine - 2.0 * cosine) / 5.0;
    let front_y = 0.7 * cosine;
    let head_tail = 0.09 * cosine * factor;
    adds(p, "head", 4, head_tail);
    adds(p, "tail", 4, head_tail);
    let gill = (0.6 - 0.08 * (cosine * cosine + 2.0 * sway.msin())) * factor;
    adds(p, "top_gills", 3, gill);
    adds(p, "left_gills", 4, -gill);
    adds(p, "right_gills", 4, gill);
    let hind_x = 0.942_477_9 * factor;
    let front_x = 1.099_557_4 * factor;
    adds(p, "left_hind_leg", 3, hind_x);
    adds(p, "left_hind_leg", 4, (1.5 - hind_y) * factor);
    adds(p, "left_hind_leg", 5, -0.1 * factor);
    adds(p, "left_front_leg", 3, front_x);
    adds(p, "left_front_leg", 4, (rad(PI / 2.0) - front_y) * factor);
    adds(p, "right_hind_leg", 3, hind_x);
    adds(p, "right_hind_leg", 4, (-1.0 - hind_y) * factor);
    adds(p, "right_front_leg", 3, front_x);
    adds(p, "right_front_leg", 4, (rad(-PI / 2.0) - front_y) * factor);
}
fn axolotl_hover(p: &mut Poses, age: f32, factor: f32) {
    if factor <= 1.0e-5 {
        return;
    }
    let sway = age * 0.075;
    let cosine = sway.mcos();
    let sine = sway.msin() * 0.15;
    let body_x = (-0.15 + 0.075 * cosine) * factor;
    adds(p, "body", 3, body_x);
    adds(p, "body", 1, -(sine * factor));
    adds(p, "head", 3, -body_x);
    adds(p, "top_gills", 3, 0.2 * cosine * factor);
    let gill_y = (-0.3 * cosine - 0.19) * factor;
    adds(p, "left_gills", 4, gill_y);
    adds(p, "right_gills", 4, -gill_y);
    adds(
        p,
        "left_hind_leg",
        3,
        (rad(PI * 3.0 / 4.0) - cosine * 0.11) * factor,
    );
    adds(p, "left_hind_leg", 4, 0.471_238_94 * factor);
    adds(p, "left_hind_leg", 5, 1.727_876_1 * factor);
    adds(
        p,
        "left_front_leg",
        3,
        (rad(PI / 4.0) - cosine * 0.2) * factor,
    );
    adds(p, "left_front_leg", 4, 2.042_035 * factor);
    adds(p, "tail", 4, 0.5 * cosine * factor);
}
fn axolotl_swim(p: &mut Poses, age: f32, x_rot: f32, factor: f32) {
    if factor <= 1.0e-5 {
        return;
    }
    let sway = age * 0.33;
    let sine = sway.msin();
    let cosine = sway.mcos();
    let body_sway = 0.13 * sine;
    adds(p, "body", 3, (x_rot * rad(PI / 180.0) + body_sway) * factor);
    adds(p, "head", 3, -(body_sway * 1.8 * factor));
    adds(p, "body", 1, -(0.45 * cosine * factor));
    adds(p, "top_gills", 3, (-0.5 * sine - 0.8) * factor);
    let gill_y = (0.3 * sine + 0.9) * factor;
    adds(p, "left_gills", 4, gill_y);
    adds(p, "right_gills", 4, -gill_y);
    let tail = p.get("tail")[4] + 0.3 * (sway * 0.9).mcos() * factor;
    p.yrot("tail", tail);
    adds(p, "left_hind_leg", 3, 1.884_955_8 * factor);
    adds(p, "left_hind_leg", 4, -0.4 * sine * factor);
    adds(p, "left_hind_leg", 5, rad(PI / 2.0) * factor);
    adds(p, "left_front_leg", 3, 1.884_955_8 * factor);
    adds(p, "left_front_leg", 4, (-0.2 * cosine - 0.1) * factor);
    adds(p, "left_front_leg", 5, rad(PI / 2.0) * factor);
}
fn axolotl_dead(p: &mut Poses, factor: f32) {
    if factor <= 1.0e-5 {
        return;
    }
    adds(p, "left_hind_leg", 3, 1.413_716_7 * factor);
    adds(p, "left_hind_leg", 4, 1.099_557_4 * factor);
    adds(p, "left_hind_leg", 5, rad(PI / 4.0) * factor);
    adds(p, "left_front_leg", 3, rad(PI / 4.0) * factor);
    adds(p, "left_front_leg", 4, 2.042_035 * factor);
    adds(p, "body", 3, -0.15 * factor);
    adds(p, "body", 5, 0.35 * factor);
}

// ---- frog -----------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct Frog {
    pub swimming: bool,
    pub jump: AnimationState,
    pub croak: AnimationState,
    pub tongue: AnimationState,
    pub swim_idle: AnimationState,
}
/// `FrogModel.setupAnim`.
pub fn frog(p: &mut Poses, s: &State, f: &Frog, a: &Animations) {
    run(a, "FrogAnimation.FROG_JUMP", &f.jump, s, p);
    run(a, "FrogAnimation.FROG_CROAK", &f.croak, s, p);
    run(a, "FrogAnimation.FROG_TONGUE", &f.tongue, s, p);
    if f.swimming {
        walk(a, "FrogAnimation.FROG_SWIM", s, 1.0, 2.5, p);
    } else {
        walk(a, "FrogAnimation.FROG_WALK", s, 1.5, 2.5, p);
    }
    run(a, "FrogAnimation.FROG_IDLE_WATER", &f.swim_idle, s, p);
    p.visible("croaking_body", f.croak.started.is_some());
}

// ---- rabbit ---------------------------------------------------------------
/// `RabbitModel.setupAnim`, 1.21.1 form: the hop is procedural, not
/// keyframed — there is no `RabbitAnimation` or `BabyRabbitAnimation` in
/// 1.21.1 or 1.21.2, and the head look is unconditional (the nose, head and
/// both ears pitch with the head; the ears splay `PI / 12` from the nose).
/// `jump_completion` is `Rabbit.getJumpCompletion(partialTick)`.
pub fn rabbit(p: &mut Poses, s: &State, jump_completion: f32) {
    let pitch = s.x_rot * rad(PI / 180.0);
    let yaw = s.y_rot * rad(PI / 180.0);
    for part in ["nose", "head", "right_ear", "left_ear"] {
        p.xrot(part, pitch);
    }
    p.yrot("nose", yaw);
    p.yrot("head", yaw);
    p.yrot("right_ear", yaw - rad(PI / 12.0));
    p.yrot("left_ear", yaw + rad(PI / 12.0));
    let jump = (jump_completion * FPI).msin();
    let haunch = (jump * 50.0 - 21.0) * rad(PI / 180.0);
    p.xrot("left_haunch", haunch);
    p.xrot("right_haunch", haunch);
    let rear = jump * 50.0 * rad(PI / 180.0);
    p.xrot("left_hind_foot", rear);
    p.xrot("right_hind_foot", rear);
    let front = (jump * -40.0 - 11.0) * rad(PI / 180.0);
    p.xrot("left_front_leg", front);
    p.xrot("right_front_leg", front);
}

// ---- fox ------------------------------------------------------------------
#[derive(Clone, Copy, Debug, Default)]
pub struct Fox {
    pub crouching: bool,
    pub sleeping: bool,
    pub sitting: bool,
    /// Kept for the adapter: neither 1.21.1 nor 1.21.2 gives a pouncing fox
    /// a pose, so `fox()` ignores it.
    pub pouncing: bool,
    pub faceplanted: bool,
    pub head_roll_angle: f32,
    pub crouch_amount: f32,
    /// `FoxModel.legMotionPos` as a phase: vanilla gains 0.67 per rendered
    /// frame while faceplanted, so the adapter supplies
    /// `(age + partial) * 0.67 * 3.0` (three frames a tick at 60 fps) —
    /// the same wiggle rate, with a phase tied to age rather than to the
    /// fox's faceplant history.
    pub leg_motion_pos: f32,
}
/// `FoxModel.setupAnim`, 1.21.1 form: the walk is procedural for cubs and
/// adults alike (no `FoxBabyAnimation` in 1.21.1 or 1.21.2); crouching has
/// no `ageScale` (the head and body rise by the full `crouchAmount`, and
/// the wiggle is `cos(age) * 0.01`); sleeping cubs share the adult head
/// `(1, 19.49, -3)` and only differ in body `z` and tail angle; sitting
/// cubs share the adult body, tail and legs and only differ in the head.
pub fn fox(p: &mut Poses, s: &State, f: &Fox) {
    let baby = s.baby;
    // setWalkingPose: procedural for every fox.
    p.zrot("head", f.head_roll_angle);
    let (pos, speed) = (s.pos, s.speed);
    p.xrot("right_hind_leg", (pos * 0.6662).mcos() * 1.4 * speed);
    p.xrot("left_hind_leg", (pos * 0.6662 + FPI).mcos() * 1.4 * speed);
    p.xrot("right_front_leg", (pos * 0.6662 + FPI).mcos() * 1.4 * speed);
    p.xrot("left_front_leg", (pos * 0.6662).mcos() * 1.4 * speed);
    if f.crouching {
        // setCrouchingPose: `body.xRot` is `PI / 2 + 0.10471976`
        // absolutely, and the rises take the full crouch amount.
        adds(p, "body", 3, 0.104_719_76);
        adds(p, "head", 1, f.crouch_amount);
        adds(p, "body", 1, f.crouch_amount);
        let wiggle = s.age.mcos() * 0.01;
        p.yrot("body", wiggle);
        p.zrot("right_hind_leg", wiggle);
        p.zrot("left_hind_leg", wiggle);
        p.zrot("right_front_leg", wiggle / 2.0);
        p.zrot("left_front_leg", wiggle / 2.0);
    } else if f.sleeping {
        // setSleepingPose: the adult body is `(0, 21, -6)` and the cub
        // body `(0, 21, -2)`; the head is `(1, 19.49, -3)` for both.
        for leg in [
            "right_hind_leg",
            "left_hind_leg",
            "right_front_leg",
            "left_front_leg",
        ] {
            p.visible(leg, false);
        }
        p.zrot("body", rad(-PI / 2.0));
        adds(p, "body", 1, 5.0);
        if baby {
            adds(p, "body", 2, 4.0);
            p.xrot("tail", -2.181_661_6);
        } else {
            p.xrot("tail", rad(-PI * 5.0 / 6.0));
        }
        adds(p, "head", 0, 2.0);
        adds(p, "head", 1, 2.99);
        p.yrot("head", rad(-PI * 2.0 / 3.0));
        p.zrot("head", 0.0);
    } else if f.sitting {
        // setSittingPose: the cub differs from the adult only in the head
        // (`(-1, 13, -3.75)` vs `(-1, 10, -0.25)`).
        p.xrot("head", 0.0);
        p.yrot("head", 0.0);
        p.xrot("body", rad(PI / 6.0));
        adds(p, "body", 1, -7.0);
        adds(p, "body", 2, 3.0);
        p.xrot("tail", rad(PI / 4.0));
        adds(p, "tail", 2, -1.0);
        if baby {
            adds(p, "head", 1, -3.5);
            adds(p, "head", 2, -0.75);
        } else {
            adds(p, "head", 1, -6.5);
            adds(p, "head", 2, 2.75);
        }
        p.xrot("right_hind_leg", rad(-PI * 5.0 / 12.0));
        adds(p, "right_hind_leg", 1, 4.0);
        adds(p, "right_hind_leg", 2, -0.25);
        p.xrot("left_hind_leg", rad(-PI * 5.0 / 12.0));
        adds(p, "left_hind_leg", 1, 4.0);
        adds(p, "left_hind_leg", 2, -0.25);
        p.xrot("right_front_leg", rad(-PI / 12.0));
        p.xrot("left_front_leg", rad(-PI / 12.0));
    }
    if !f.sleeping && !f.faceplanted && !f.crouching {
        p.xrot("head", s.x_rot * rad(PI / 180.0));
        p.yrot("head", s.y_rot * rad(PI / 180.0));
    }
    if f.sleeping {
        p.xrot("head", 0.0);
        p.yrot("head", rad(-PI * 2.0 / 3.0));
        p.zrot("head", (s.age * 0.027).mcos() / 22.0);
    }
    if f.faceplanted {
        let m = f.leg_motion_pos;
        p.xrot("right_hind_leg", (m * 0.4662).mcos() * 0.1);
        p.xrot("left_hind_leg", (m * 0.4662 + FPI).mcos() * 0.1);
        p.xrot("right_front_leg", (m * 0.4662 + FPI).mcos() * 0.1);
        p.xrot("left_front_leg", (m * 0.4662).mcos() * 0.1);
    }
}

// ---- adapters ---------------------------------------------------------------
/// `Rabbit.getJumpCompletion(partialTick)` from the client hop clock:
/// `mobs/rabbit.rs` keeps it in `extra.ints[4]` (ticks) and `extra.ints[5]`
/// (duration); `hop_event` starts it on entity event 1 and `post_tick`
/// advances it. 0 while no hop is running (`jumpDuration == 0`).
fn rabbit_jump_completion(m: &Mob, partial: f32) -> f32 {
    let duration = m.extra.ints[5] as f32;
    if duration == 0.0 {
        0.0
    } else {
        (m.extra.ints[4] as f32 + partial) / duration
    }
}

/// Dispatch for the species ported here; `false` when `m` is not one of them.
pub fn anim(m: &Mob, s: &State, p: &mut Poses, a: &Animations) -> bool {
    let st = &m.anim.states;
    match m.species() {
        Species::Goat => goat(p, s, &Goat::from_mob(m)),
        Species::PolarBear => polar_bear(p, s, super::polar_bear::standing_scale(m, s.partial)),
        Species::Panda => panda(p, s, &super::panda::pose(m, s.partial)),
        Species::Llama | Species::TraderLlama => {
            llama(p, s, m.extra.chested && !s.baby);
        }
        Species::Turtle => turtle(
            p,
            s,
            &Turtle {
                on_land: !m.fluids.in_water && m.on_ground,
                laying_egg: m.extra.flag2,
                has_egg: m.extra.flag,
            },
        ),
        Species::Strider => strider(p, s, m.rider.is_some()),
        Species::SnowGolem => snow_golem(p, s),
        Species::Silverfish => silverfish(p, s),
        Species::Endermite => endermite(p, s),
        Species::Parrot => {
            let flap = m.anim.flap_o + (m.anim.flap - m.anim.flap_o) * s.partial;
            let speed = m.anim.flap_speed_o + (m.anim.flap_speed - m.anim.flap_speed_o) * s.partial;
            // `Parrot.isFlying` is `!onGround`, in water too.
            let pose = if m.extra.party_jukebox.is_some() {
                ParrotPose::Party
            } else if m.extra.sitting {
                ParrotPose::Sitting
            } else if !m.on_ground {
                ParrotPose::Flying
            } else {
                ParrotPose::Standing
            };
            parrot(p, s, pose, (flap.msin() + 1.0) * speed);
        }
        Species::Bee => bee(
            p,
            s,
            &Bee {
                has_stinger: !super::bee::has_stung(m),
                on_ground: m.on_ground && m.velocity.length_squared() < 1.0e-7,
                // The anger end time is cleared the tick after it passes.
                angry: super::bee::get(m).is_some_and(|b| b.anger_end > 0),
                // Bee.getRollAmount(partialTick).
                roll_amount: super::bee::get(m)
                    .map_or(0.0, |b| b.roll_o + (b.roll - b.roll_o) * s.partial),
            },
        ),
        Species::Bat => bat(p, s, m.extra.flag, &st[0], &st[1], a),
        Species::Armadillo => armadillo(
            p,
            s,
            &Armadillo {
                hiding_in_shell: super::armadillo::hiding_in_shell(m),
                roll_out: st[0],
                roll_up: st[1],
                peek: st[2],
            },
            a,
        ),
        Species::Axolotl => axolotl(p, s, &Axolotl::from_mob(m, s.partial), a),
        Species::Frog => frog(
            p,
            s,
            &Frog {
                swimming: m.fluids.in_water,
                jump: st[0],
                croak: st[1],
                tongue: st[2],
                swim_idle: st[3],
            },
            a,
        ),
        Species::Rabbit => rabbit(p, s, rabbit_jump_completion(m, s.partial)),
        Species::Fox => fox(p, s, &super::fox::pose(m, s.partial)),
        _ => return false,
    }
    true
}
impl Axolotl {
    pub fn from_mob(m: &Mob, partial: f32) -> Self {
        let x = &m.extra.axolotl;
        Self {
            playing_dead: x.factor(0, partial),
            in_water: x.factor(1, partial),
            on_ground: x.factor(2, partial),
            moving: x.factor(3, partial),
            // Native baby model deliberately reads walkAnimationState, not its underwater counterpart.
            walk: x.states[0],
            swim: x.states[1],
            idle_on_ground: x.states[3],
            idle_underwater: x.states[4],
            idle_underwater_on_ground: x.states[5],
            play_dead: x.states[6],
        }
    }
}

// ---- 1.21.1 pinning tests ---------------------------------------------------
// Expected values are the 1.21.1 vanilla formulas evaluated independently
// (f64 trig, then cast), never the code under test.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::Part;
    use serde_json::json;

    fn state(age: f32, baby: bool) -> State {
        State {
            pos: 0.0,
            speed: 0.0,
            age,
            y_rot: 0.0,
            x_rot: 0.0,
            swing: 0.0,
            baby,
            partial: 0.0,
        }
    }
    fn part(name: &str, pose: [f32; 9]) -> Part {
        Part {
            name: name.into(),
            pose,
            polygons: Vec::new(),
            children: Vec::new(),
        }
    }
    fn root(children: Vec<Part>) -> Part {
        Part {
            name: "root".into(),
            pose: [0.0; 9],
            polygons: Vec::new(),
            children,
        }
    }
    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }
    /// The 1.21.1 layer defaults for the parts a test reads.
    fn parrot_model() -> Part {
        root(vec![
            part("head", [0.0, 15.69, -2.76, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("body", [0.0, 16.5, -3.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("tail", [0.0, 21.07, 1.16, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part(
                "left_wing",
                [1.5, 16.94, -2.76, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "right_wing",
                [-1.5, 16.94, -2.76, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part("left_leg", [1.0, 22.0, -1.05, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part(
                "right_leg",
                [-1.0, 22.0, -1.05, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part("feather", [0.0; 9]),
        ])
    }
    fn polar_bear_model() -> Part {
        root(vec![
            part("head", [0.0, 10.0, -16.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("body", [0.0, 9.0, 0.0, FPI / 2.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part(
                "right_hind_leg",
                [-4.5, 14.0, 6.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "left_hind_leg",
                [4.5, 14.0, 6.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "right_front_leg",
                [-3.5, 14.0, -8.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "left_front_leg",
                [3.5, 14.0, -8.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
        ])
    }
    fn fox_model() -> Part {
        root(vec![
            part("head", [-1.0, 16.5, -3.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part(
                "body",
                [0.0, 16.0, -6.0, FPI / 2.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "tail",
                [-4.0, 15.0, -1.0, -0.052_359_88, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "right_hind_leg",
                [-5.0, 17.5, 7.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "left_hind_leg",
                [-1.0, 17.5, 7.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "right_front_leg",
                [-3.5, 17.5, -6.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
            part(
                "left_front_leg",
                [3.5, 17.5, -6.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ),
        ])
    }
    fn rabbit_model() -> Part {
        root(
            [
                "head",
                "nose",
                "right_ear",
                "left_ear",
                "left_haunch",
                "right_haunch",
                "left_hind_foot",
                "right_hind_foot",
                "left_front_leg",
                "right_front_leg",
            ]
            .into_iter()
            .map(|n| part(n, [0.0; 9]))
            .collect(),
        )
    }
    fn bee_model() -> Part {
        root(vec![
            part("bone", [0.0, 19.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("stinger", [0.0; 9]),
            part("left_wing", [0.0; 9]),
            part("right_wing", [0.0; 9]),
            part("front_legs", [0.0; 9]),
            part("middle_legs", [0.0; 9]),
            part("back_legs", [0.0; 9]),
            part("left_antenna", [0.0; 9]),
            part("right_antenna", [0.0; 9]),
        ])
    }
    fn strider_model() -> Part {
        root(vec![
            part("body", [0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("left_leg", [0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("right_leg", [0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            part("right_bottom_bristle", [0.0; 9]),
            part("right_middle_bristle", [0.0; 9]),
            part("right_top_bristle", [0.0; 9]),
            part("left_top_bristle", [0.0; 9]),
            part("left_middle_bristle", [0.0; 9]),
            part("left_bottom_bristle", [0.0; 9]),
        ])
    }

    fn turtle_model() -> Part {
        root(vec![
            part("head", [0.0; 9]),
            part("body", [0.0; 9]),
            part("right_hind_leg", [0.0; 9]),
            part("left_hind_leg", [0.0; 9]),
            part("right_front_leg", [0.0; 9]),
            part("left_front_leg", [0.0; 9]),
            part("egg_belly", [0.0; 9]),
        ])
    }

    /// `ParrotModel.setupAnim` (1.21.1): the party dances to the integer
    /// `tickCount` — at age 10.7 the head follows `cos(10)` / `sin(10)`,
    /// not `cos(10.7)` / `sin(10.7)`.
    #[test]
    fn a_partying_parrot_dances_to_the_integer_tick_count() {
        let mut p = Poses::new(&parrot_model());
        let s = state(10.7, false);
        parrot(&mut p, &s, ParrotPose::Party, 0.0);
        let (cos10, sin10) = ((10.0f64).cos() as f32, (10.0f64).sin() as f32);
        assert!(close(p.get("head")[0], cos10));
        assert!(close(p.get("head")[1], 15.69 + sin10));
        assert!(close(p.get("head")[5], sin10 * 0.4));
        assert!((p.get("head")[0] - (10.7f64).cos() as f32).abs() > 0.01);
    }

    /// `ParrotModel.prepare` (1.21.1): a partying parrot splays its legs
    /// (`zRot ∓0.34906584`) while it dances.
    #[test]
    fn a_partying_parrot_splays_its_legs() {
        let mut p = Poses::new(&parrot_model());
        parrot(&mut p, &state(0.0, false), ParrotPose::Party, 0.0);
        assert!(close(p.get("left_leg")[5], -0.349_065_84));
        assert!(close(p.get("right_leg")[5], 0.349_065_84));
    }

    /// `ParrotModel.prepare` (1.21.1): the rest pose is set here, not in
    /// the layer — the body, wings and legs carry their base rotations.
    #[test]
    fn a_parrot_carries_its_prepare_rest_pose() {
        let mut p = Poses::new(&parrot_model());
        parrot(&mut p, &state(0.0, false), ParrotPose::Standing, 0.0);
        assert!(close(p.get("body")[3], 0.4937));
        assert!(close(p.get("feather")[3], -0.2214));
        assert!(close(p.get("left_wing")[3], -0.6981));
        assert!(close(p.get("left_wing")[4], -FPI));
        assert!(close(p.get("left_leg")[3], -0.0299));
        assert!(close(p.get("left_leg")[1], 22.0));
    }

    /// `ParrotModel.prepare` (1.21.1): sitting sets the tail to
    /// `1.5388988` absolutely, folds the legs (`xRot += PI / 2`,
    /// `y += 1.9` to 23.9) and tucks the wings (`zRot ∓0.0873`).
    #[test]
    fn a_sitting_parrot_folds_its_legs_and_tucks_its_wings() {
        let mut p = Poses::new(&parrot_model());
        parrot(&mut p, &state(0.0, false), ParrotPose::Sitting, 0.0);
        assert!(close(p.get("tail")[3], 1.538_898_8));
        assert!(close(p.get("head")[1], 17.59));
        assert!(close(p.get("body")[1], 18.4));
        assert!(close(p.get("tail")[1], 22.97));
        assert!(close(p.get("left_wing")[1], 18.84));
        assert!(close(p.get("left_wing")[5], -0.0873));
        assert!(close(p.get("right_wing")[5], 0.0873));
        assert!(close(
            p.get("left_leg")[3],
            ((std::f64::consts::PI / 2.0) - 0.0299) as f32
        ));
        assert!(close(p.get("left_leg")[1], 23.9));
        assert!(close(p.get("right_leg")[1], 23.9));
    }

    /// `ParrotModel.setupAnim` (1.21.1): standing walks the legs and
    /// flutters the tail from `1.015`; flying folds the legs
    /// (`xRot += 0.6981317`) instead of walking them, and flutters the
    /// same tail.
    #[test]
    fn a_flying_parrot_folds_its_legs_instead_of_walking_them() {
        let mut s = state(0.0, false);
        s.speed = 1.0;
        let mut p = Poses::new(&parrot_model());
        parrot(&mut p, &s, ParrotPose::Standing, 0.0);
        assert!(close(p.get("tail")[3], 1.315));
        assert!(close(p.get("left_leg")[3], -0.0299 + 1.4));
        let mut p = Poses::new(&parrot_model());
        parrot(&mut p, &s, ParrotPose::Flying, 0.0);
        assert!(close(p.get("tail")[3], 1.315));
        assert!(close(p.get("left_leg")[3], -0.0299 + 0.698_131_7));
    }

    /// `PolarBearModel.setupAnim` (1.21.1): at full stand the cub's head
    /// rises by 19 / 9, the adult's by 24 / 13 — but the body rises by the
    /// full 2 for both, with no `ageScale`.
    #[test]
    fn a_rearing_polar_bear_cub_rises_less_than_the_adult_only_at_the_head() {
        let mut s = state(0.0, false);
        let mut p = Poses::new(&polar_bear_model());
        polar_bear(&mut p, &s, 1.0);
        assert!(close(p.get("body")[1], 11.0));
        assert!(close(p.get("head")[1], -14.0));
        assert!(close(p.get("head")[2], -3.0));
        assert!(close(p.get("right_front_leg")[1], -6.0));
        assert!(close(p.get("right_front_leg")[2], -4.0));
        s.baby = true;
        let mut p = Poses::new(&polar_bear_model());
        polar_bear(&mut p, &s, 1.0);
        assert!(close(p.get("body")[1], 11.0));
        assert!(close(p.get("head")[1], -9.0));
        assert!(close(p.get("head")[2], -7.0));
        assert!(close(p.get("right_front_leg")[1], -6.0));
        assert!(close(p.get("right_front_leg")[2], -4.0));
    }

    /// `FoxModel.prepareMobModel` (1.21.1): a sitting cub shares the adult
    /// body, tail and legs and differs only in the head.
    #[test]
    fn a_sitting_fox_cub_differs_from_the_adult_only_in_the_head() {
        let f = Fox {
            sitting: true,
            ..Default::default()
        };
        let mut p = Poses::new(&fox_model());
        fox(&mut p, &state(0.0, true), &f);
        assert!(close(p.get("head")[1], 13.0));
        assert!(close(p.get("head")[2], -3.75));
        assert!(close(p.get("body")[1], 9.0));
        assert!(close(p.get("body")[2], -3.0));
        assert!(close(p.get("tail")[2], -2.0));
        assert!(close(p.get("right_hind_leg")[1], 21.5));
        assert!(close(p.get("right_hind_leg")[2], 6.75));
        let mut p = Poses::new(&fox_model());
        fox(&mut p, &state(0.0, false), &f);
        assert!(close(p.get("head")[1], 10.0));
        assert!(close(p.get("head")[2], -0.25));
        assert!(close(p.get("body")[1], 9.0));
    }

    /// `FoxModel.prepareMobModel` (1.21.1): a sleeping cub's body is
    /// `(0, 21, -2)` and its head `(1, 19.49, -3)` — the adult's body stays
    /// at `z = -6` with the same head.
    #[test]
    fn a_sleeping_fox_cub_tucks_its_body_further_than_the_adult() {
        let f = Fox {
            sleeping: true,
            ..Default::default()
        };
        let mut p = Poses::new(&fox_model());
        fox(&mut p, &state(0.0, true), &f);
        assert!(close(p.get("body")[1], 21.0));
        assert!(close(p.get("body")[2], -2.0));
        assert!(close(p.get("tail")[3], -2.181_661_6));
        assert!(close(p.get("head")[0], 1.0));
        assert!(close(p.get("head")[1], 19.49));
        let mut p = Poses::new(&fox_model());
        fox(&mut p, &state(0.0, false), &f);
        assert!(close(p.get("body")[2], -6.0));
        assert!(close(p.get("tail")[3], -2.617_993_8));
        assert!(close(p.get("head")[0], 1.0));
        assert!(close(p.get("head")[1], 19.49));
    }

    /// `FoxModel.prepareMobModel` + `setupAnim` (1.21.1): crouching rises
    /// by the full `crouchAmount` for cubs and adults, and the wiggle is
    /// `cos(age) * 0.01`.
    #[test]
    fn a_crouching_fox_cub_rises_by_the_full_crouch_amount() {
        let f = Fox {
            crouching: true,
            crouch_amount: 2.0,
            ..Default::default()
        };
        for baby in [true, false] {
            let mut p = Poses::new(&fox_model());
            fox(&mut p, &state(0.0, baby), &f);
            assert!(close(p.get("body")[1], 18.0));
            assert!(close(p.get("head")[1], 18.5));
            assert!(close(p.get("body")[3], 1.675_516_1));
            assert!(close(p.get("body")[4], 0.01));
        }
    }

    /// `FoxModel.prepareMobModel` (1.21.1): a cub walks procedurally with
    /// no keyframe data at all — no `FoxBabyAnimation` exists.
    #[test]
    fn a_fox_cub_walks_without_any_keyframe_data() {
        let mut s = state(0.0, true);
        s.pos = 1.0;
        s.speed = 1.0;
        let mut p = Poses::new(&fox_model());
        fox(&mut p, &s, &Fox::default());
        let leg = (0.6662f64).cos() as f32 * 1.4;
        assert!(close(p.get("right_hind_leg")[3], leg));
        assert!(close(p.get("left_front_leg")[3], leg));
        assert!(p.get("right_hind_leg")[3] > 0.5);
    }

    /// Neither 1.21.1 nor 1.21.2 gives a pouncing fox a pose.
    #[test]
    fn a_pouncing_fox_is_not_lowered() {
        let f = Fox {
            pouncing: true,
            crouch_amount: 2.0,
            ..Default::default()
        };
        let mut p = Poses::new(&fox_model());
        fox(&mut p, &state(0.0, false), &f);
        assert!(close(p.get("body")[1], 16.0));
        assert!(close(p.get("head")[1], 16.5));
    }

    /// `RabbitModel.setupAnim` (1.21.1): at `jumpCompletion = 0.5` the hop
    /// peaks (`sin(PI / 2) = 1`); the head look is unconditional and the
    /// ears splay `PI / 12` from the nose.
    #[test]
    fn a_hopping_rabbit_peaks_at_half_completion() {
        let mut s = state(0.0, false);
        s.x_rot = 30.0;
        s.y_rot = 45.0;
        let mut p = Poses::new(&rabbit_model());
        rabbit(&mut p, &s, 0.5);
        let deg = (PI / 180.0) as f32;
        assert!(close(p.get("left_haunch")[3], 29.0 * deg));
        assert!(close(p.get("right_hind_foot")[3], 50.0 * deg));
        assert!(close(p.get("left_front_leg")[3], -51.0 * deg));
        assert!(close(p.get("nose")[3], 30.0 * deg));
        assert!(close(p.get("head")[4], 45.0 * deg));
        assert!(close(p.get("right_ear")[4], 45.0 * deg - deg * 15.0));
        assert!(close(p.get("left_ear")[4], 45.0 * deg + deg * 15.0));
    }

    /// `RabbitModel.setupAnim` (1.21.1): at rest the haunches sit at
    /// `-21` degrees and the front legs at `-11` — the hop offsets, not 0.
    #[test]
    fn a_resting_rabbit_keeps_its_hop_offsets() {
        let mut p = Poses::new(&rabbit_model());
        rabbit(&mut p, &state(0.0, false), 0.0);
        let deg = (PI / 180.0) as f32;
        assert!(close(p.get("left_haunch")[3], -21.0 * deg));
        assert!(close(p.get("right_hind_foot")[3], 0.0));
        assert!(close(p.get("left_front_leg")[3], -11.0 * deg));
    }

    /// `GoatModel.setupAnim` (1.21.1): a baby goat that is not ramming
    /// holds its head level — there is no `PI / 8` tilt.
    #[test]
    fn a_baby_goat_holds_its_head_level() {
        let g = Goat {
            left_horn: true,
            right_horn: true,
            ramming_x_head_rot: 0.0,
        };
        let mut p = Poses::new(&root(vec![
            part("head", [0.0; 9]),
            part("left_horn", [0.0; 9]),
            part("right_horn", [0.0; 9]),
            part("right_hind_leg", [0.0; 9]),
            part("left_hind_leg", [0.0; 9]),
            part("right_front_leg", [0.0; 9]),
            part("left_front_leg", [0.0; 9]),
        ]));
        goat(&mut p, &state(0.0, true), &g);
        assert_eq!(p.get("head")[3], 0.0);
    }

    /// `ArmadilloModel.setupAnim` (1.21.1): a cub walks from the adult
    /// `ArmadilloAnimation.ARMADILLO_WALK` — the baby name is never read.
    #[test]
    fn an_armadillo_cub_walks_from_the_adult_animation() {
        fn walk_animation(name: &str) -> Animations {
            HashMap::from([(
                name.into(),
                Animation::parse(&json!({"length": 0.5, "looping": true,
                    "bones": {"left_hind_leg": [{"target": "rotation",
                        "keyframes": [[0, [0, 0, 0], [0, 0, 0], "linear"],
                                      [0.5, [1, 0, 0], [1, 0, 0], "linear"]]}]}})),
            )])
        }
        let model = root(vec![
            part("head", [0.0; 9]),
            part("body", [0.0; 9]),
            part("cube", [0.0; 9]),
            part("left_hind_leg", [0.0; 9]),
            part("right_hind_leg", [0.0; 9]),
            part("tail", [0.0; 9]),
        ]);
        let mut s = state(0.0, true);
        s.pos = 0.1;
        s.speed = 1.0;
        let mut p = Poses::new(&model);
        armadillo(
            &mut p,
            &s,
            &Armadillo::default(),
            &walk_animation("ArmadilloAnimation.ARMADILLO_WALK"),
        );
        assert!(p.get("left_hind_leg")[3] > 0.0);
        let mut p = Poses::new(&model);
        armadillo(
            &mut p,
            &s,
            &Armadillo::default(),
            &walk_animation("BabyArmadilloAnimation.ARMADILLO_BABY_WALK"),
        );
        assert_eq!(p.get("left_hind_leg")[3], 0.0);
    }

    /// `BeeModel.setupAnim` (1.21.1): a baby bee sways its antennae
    /// exactly like an adult — there is no baby guard on them.
    #[test]
    fn a_baby_bee_sways_its_antennae_like_an_adult() {
        let b = Bee {
            has_stinger: false,
            on_ground: false,
            angry: false,
            roll_amount: 0.0,
        };
        let sway = ((10.0f64 * 0.18).cos() * std::f64::consts::PI * 0.03) as f32;
        for baby in [true, false] {
            let mut p = Poses::new(&bee_model());
            bee(&mut p, &state(10.0, baby), &b);
            assert!(close(p.get("left_antenna")[3], sway));
            assert!(close(p.get("right_antenna")[3], sway));
        }
    }

    /// `StriderModel.setupAnim` (1.21.1): a baby strider takes the adult
    /// pose — same body and leg heights, same six bristles. Its small size
    /// comes from the renderer's `getAgeScale()`, not from this method.
    #[test]
    fn a_baby_strider_takes_the_adult_pose() {
        for baby in [true, false] {
            let mut p = Poses::new(&strider_model());
            strider(&mut p, &state(0.0, baby), false);
            assert!(close(p.get("body")[1], 2.0));
            assert!(close(p.get("left_leg")[1], 8.0));
            assert!(close(p.get("right_leg")[1], 8.0));
            assert!(close(p.get("right_bottom_bristle")[5], -1.221_730_5));
            assert!(close(p.get("right_middle_bristle")[5], -1.134_464));
            assert!(close(p.get("right_top_bristle")[5], -0.872_664_63));
            assert!(close(p.get("left_top_bristle")[5], 0.872_664_63));
            assert!(close(p.get("left_middle_bristle")[5], 1.134_464));
            assert!(close(p.get("left_bottom_bristle")[5], 1.221_730_5));
        }
    }

    /// `TurtleModel.setupAnim` (1.21.1): on land every leg's `xRot` is 0
    /// — the 1.21.2 form leaves `QuadrupedModel`'s 1.4 swing — while the
    /// `yRot`s keep the land cosines.
    #[test]
    fn a_turtle_on_land_holds_every_leg_still() {
        let mut s = state(0.0, false);
        s.pos = 1.0;
        s.speed = 1.0;
        let mut p = Poses::new(&turtle_model());
        turtle(
            &mut p,
            &s,
            &Turtle {
                on_land: true,
                laying_egg: false,
                has_egg: false,
            },
        );
        let swing = (5.0f32).mcos();
        assert!(close(p.get("right_front_leg")[4], -swing * 8.0));
        assert!(close(p.get("left_front_leg")[4], swing * 8.0));
        assert!(close(p.get("right_hind_leg")[4], -swing * 3.0));
        assert!(close(p.get("left_hind_leg")[4], swing * 3.0));
        for leg in [
            "right_hind_leg",
            "left_hind_leg",
            "right_front_leg",
            "left_front_leg",
        ] {
            assert_eq!(p.get(leg)[3], 0.0);
        }
        assert_eq!(p.get("right_front_leg")[5], 0.0);
        assert_eq!(p.get("left_front_leg")[5], 0.0);
    }

    /// `TurtleModel.setupAnim` (1.21.1): a laying turtle on land swings
    /// its front legs four times as fast and twice as hard.
    #[test]
    fn a_laying_turtle_swings_its_front_legs_harder() {
        let mut s = state(0.0, false);
        s.pos = 1.0;
        s.speed = 1.0;
        let mut p = Poses::new(&turtle_model());
        turtle(
            &mut p,
            &s,
            &Turtle {
                on_land: true,
                laying_egg: true,
                has_egg: false,
            },
        );
        let front = (20.0f32).mcos();
        assert!(close(p.get("right_front_leg")[4], -front * 16.0));
        assert!(close(p.get("left_front_leg")[4], front * 16.0));
        assert_eq!(p.get("right_hind_leg")[3], 0.0);
        assert_eq!(p.get("left_hind_leg")[3], 0.0);
    }

    /// `TurtleModel.setupAnim` (1.21.1): swimming zeroes the front legs'
    /// `xRot` — the 1.21.2 form leaves `QuadrupedModel`'s 1.4 swing —
    /// while the hind legs and front `zRot`s keep the slow swim.
    #[test]
    fn a_swimming_turtle_zeroes_its_front_legs_x_rot() {
        let mut s = state(0.0, false);
        s.pos = 1.0;
        s.speed = 1.0;
        let mut p = Poses::new(&turtle_model());
        turtle(
            &mut p,
            &s,
            &Turtle {
                on_land: false,
                laying_egg: false,
                has_egg: false,
            },
        );
        let swing = (0.6662f32 * 0.6).mcos() * 0.5;
        assert!(close(p.get("right_hind_leg")[3], swing));
        assert!(close(p.get("left_hind_leg")[3], -swing));
        assert!(close(p.get("right_front_leg")[5], -swing));
        assert!(close(p.get("left_front_leg")[5], swing));
        assert_eq!(p.get("right_front_leg")[3], 0.0);
        assert_eq!(p.get("left_front_leg")[3], 0.0);
    }

    /// `TurtleModel.setupAnim` + `renderToBuffer` (1.21.1): an adult
    /// carrying an egg shows the belly and drops the whole model 0.08
    /// blocks (`root.y` −1.28), not the 1.21.2 `root.y` −1; a baby never
    /// shows the belly and never drops.
    #[test]
    fn an_egg_carrying_turtle_drops_by_0_08_blocks() {
        let mut p = Poses::new(&turtle_model());
        turtle(
            &mut p,
            &state(0.0, false),
            &Turtle {
                on_land: true,
                laying_egg: false,
                has_egg: true,
            },
        );
        assert!(!p.is_hidden_named("egg_belly"));
        assert!(close(p.get("root")[1], -1.28));
        let mut p = Poses::new(&turtle_model());
        turtle(
            &mut p,
            &state(0.0, false),
            &Turtle {
                on_land: true,
                laying_egg: false,
                has_egg: false,
            },
        );
        assert!(p.is_hidden_named("egg_belly"));
        assert!(close(p.get("root")[1], 0.0));
        let mut p = Poses::new(&turtle_model());
        turtle(
            &mut p,
            &state(0.0, true),
            &Turtle {
                on_land: true,
                laying_egg: false,
                has_egg: true,
            },
        );
        assert!(p.is_hidden_named("egg_belly"));
        assert!(close(p.get("root")[1], 0.0));
    }
}
