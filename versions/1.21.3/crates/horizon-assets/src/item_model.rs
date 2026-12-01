//! The 1.21.3 client item definitions (`assets/<ns>/models/item/*.json`):
//! a block model plus `overrides` — a list of predicate thresholds naming
//! another model — evaluated by `ItemProperties` (`BakedOverrides`),
//! and the resolver that turns one stack into render layers
//! (`ItemModelShaper.getItemModel` + `BakedOverrides.findOverride`).
//!
//! Baked geometry lives in [`crate::item_bake`]; this module decides *which*
//! model, tints and foil each layer gets. An item JSON's `parent`,
//! `textures`, `display` and `elements` belong to the baked block model, not
//! to this module: the base model id is the file's own `item/<name>`.
use crate::{
    json::{DecodeError, error as err},
    math::Mat4,
};
use serde_json::{Map, Value};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

mod special;
pub use special::{SpecialKind, SpecialModel};

/// A node of another namespace, which Horizon has no renderer for.
pub(crate) fn is_foreign(id: &str) -> bool {
    !id.starts_with("minecraft:")
}

type Result<T> = std::result::Result<T, DecodeError>;

/// `BuiltInRegistries.DATA_COMPONENT_TYPE` (the fixture reports it as the
/// `components` row, so the harness checks it against the jar's registry).
pub const DATA_COMPONENT_TYPES: [&str; 67] = [
    "minecraft:attribute_modifiers",
    "minecraft:banner_patterns",
    "minecraft:base_color",
    "minecraft:bees",
    "minecraft:block_entity_data",
    "minecraft:block_state",
    "minecraft:bucket_entity_data",
    "minecraft:bundle_contents",
    "minecraft:can_break",
    "minecraft:can_place_on",
    "minecraft:charged_projectiles",
    "minecraft:consumable",
    "minecraft:container",
    "minecraft:container_loot",
    "minecraft:creative_slot_lock",
    "minecraft:custom_data",
    "minecraft:custom_model_data",
    "minecraft:custom_name",
    "minecraft:damage",
    "minecraft:damage_resistant",
    "minecraft:death_protection",
    "minecraft:debug_stick_state",
    "minecraft:dyed_color",
    "minecraft:enchantable",
    "minecraft:enchantment_glint_override",
    "minecraft:enchantments",
    "minecraft:entity_data",
    "minecraft:equippable",
    "minecraft:firework_explosion",
    "minecraft:fireworks",
    "minecraft:food",
    "minecraft:glider",
    "minecraft:hide_additional_tooltip",
    "minecraft:hide_tooltip",
    "minecraft:instrument",
    "minecraft:intangible_projectile",
    "minecraft:item_model",
    "minecraft:item_name",
    "minecraft:jukebox_playable",
    "minecraft:lock",
    "minecraft:lodestone_tracker",
    "minecraft:lore",
    "minecraft:map_color",
    "minecraft:map_decorations",
    "minecraft:map_id",
    "minecraft:map_post_processing",
    "minecraft:max_damage",
    "minecraft:max_stack_size",
    "minecraft:note_block_sound",
    "minecraft:ominous_bottle_amplifier",
    "minecraft:pot_decorations",
    "minecraft:potion_contents",
    "minecraft:profile",
    "minecraft:rarity",
    "minecraft:recipes",
    "minecraft:repair_cost",
    "minecraft:repairable",
    "minecraft:stored_enchantments",
    "minecraft:suspicious_stew_effects",
    "minecraft:tool",
    "minecraft:tooltip_style",
    "minecraft:trim",
    "minecraft:unbreakable",
    "minecraft:use_cooldown",
    "minecraft:use_remainder",
    "minecraft:writable_book_content",
    "minecraft:written_book_content",
];

// ---------------------------------------------------------------------------
// Display contexts
// ---------------------------------------------------------------------------

/// `ItemDisplayContext`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DisplayContext {
    None,
    ThirdPersonLeftHand,
    ThirdPersonRightHand,
    FirstPersonLeftHand,
    FirstPersonRightHand,
    Head,
    Gui,
    Ground,
    Fixed,
    OnShelf,
}
impl DisplayContext {
    pub const ALL: [Self; 10] = [
        Self::None,
        Self::ThirdPersonLeftHand,
        Self::ThirdPersonRightHand,
        Self::FirstPersonLeftHand,
        Self::FirstPersonRightHand,
        Self::Head,
        Self::Gui,
        Self::Ground,
        Self::Fixed,
        Self::OnShelf,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::ThirdPersonLeftHand => "thirdperson_lefthand",
            Self::ThirdPersonRightHand => "thirdperson_righthand",
            Self::FirstPersonLeftHand => "firstperson_lefthand",
            Self::FirstPersonRightHand => "firstperson_righthand",
            Self::Head => "head",
            Self::Gui => "gui",
            Self::Ground => "ground",
            Self::Fixed => "fixed",
            Self::OnShelf => "on_shelf",
        }
    }
    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }
    /// `ItemDisplayContext.leftHand`.
    pub fn left_hand(self) -> bool {
        matches!(self, Self::ThirdPersonLeftHand | Self::FirstPersonLeftHand)
    }
}

// ---------------------------------------------------------------------------
// Decoding helpers (DataFixerUpper `JsonOps` semantics)
// ---------------------------------------------------------------------------

fn object(v: &Value) -> Result<&Map<String, Value>> {
    v.as_object().ok_or_else(|| err("expected object"))
}
/// A present, non-null field (`JsonOps` maps `null` to an absent key).
fn get<'a>(m: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    m.get(key).filter(|v| !v.is_null())
}
fn required<'a>(m: &'a Map<String, Value>, key: &str) -> Result<&'a Value> {
    get(m, key).ok_or_else(|| err(&format!("missing {key}")))
}
/// `Codec.FLOAT`: numbers, and booleans as 1 and 0.
fn float(v: &Value) -> Result<f32> {
    match v {
        Value::Number(n) => n
            .to_string()
            .parse()
            .or_else(|_| n.as_f64().map(|f| f as f32).ok_or(()))
            .map_err(|()| err("invalid float")),
        _ => Err(err("expected float")),
    }
}
/// `Codec.INT`: `Number.intValue`, truncating toward zero and saturating
/// like a Java narrowing of a double (longs keep their low 32 bits).
fn int(v: &Value) -> Result<i32> {
    match v {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i as i32)
            } else if let Some(u) = n.as_u64() {
                Ok(u as i32)
            } else {
                Ok(n.as_f64().ok_or_else(|| err("invalid int"))? as i32)
            }
        }
        _ => Err(err("expected int")),
    }
}
/// `GsonHelper.getAsString`: any JSON primitive stringifies (a number
/// model id parses as `minecraft:42`); objects and arrays fail.
fn gson_string(v: &Value) -> Result<String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(b.to_string()),
        _ => Err(err("expected string")),
    }
}
fn string(v: &Value) -> Result<String> {
    v.as_str()
        .map(str::to_owned)
        .ok_or_else(|| err("expected string"))
}
fn list(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| err("expected list"))
}
/// `Identifier.CODEC`: a lowercase `namespace:path`, defaulting the namespace.
pub fn identifier(name: &str) -> Result<String> {
    let (namespace, path) = match name.split_once(':') {
        Some((n, p)) => (if n.is_empty() { "minecraft" } else { n }, p),
        None => ("minecraft", name),
    };
    let valid = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c);
    if path.contains(':')
        || !namespace.bytes().all(valid)
        || !path.bytes().all(|c| valid(c) || c == b'/')
    {
        return Err(err("invalid resource identifier"));
    }
    Ok(format!("{namespace}:{path}"))
}
fn ident(v: &Value) -> Result<String> {
    identifier(&string(v)?)
}
fn argb(a: i32, r: i32, g: i32, b: i32) -> i32 {
    (a & 255) << 24 | (r & 255) << 16 | (g & 255) << 8 | (b & 255)
}
fn opaque(color: i32) -> i32 {
    color | (0xFF00_0000u32 as i32)
}

// ---------------------------------------------------------------------------
// The model definition
// ---------------------------------------------------------------------------

/// One `overrides` entry: the model to use when every predicate holds
/// (`BakedOverrides$BakedOverride`, whose matchers all require the evaluated
/// property to be at least the threshold).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemOverride {
    pub model: String,
    pub predicates: Vec<(String, f32)>,
}

/// One `models/item/<name>.json` file: its own model id plus the overrides
/// that replace it, and the needle state the `time` and `angle` properties
/// keep (`ItemProperties$1` and `CompassItemPropertyFunction` keep one
/// wobble each, shared by every stack of the item).
///
/// 1.21.3 has no `hand_animation_on_swap`, `oversized_in_gui` or
/// `swap_animation_scale` in the JSON: the swap animation always plays and
/// nothing draws oversized, so the three stay at their defaults.
#[derive(Clone, Debug)]
pub struct ClientItem {
    /// This file's own model id (`item/<name>`), the base model.
    pub base: String,
    pub overrides: Vec<ItemOverride>,
    pub hand_animation_on_swap: bool,
    pub oversized_in_gui: bool,
    pub swap_animation_scale: f32,
    /// The `time` property's wobble (one needle).
    pub time: Arc<NeedleState>,
    /// The `angle` property's wobbles (target, then random spin).
    pub compass: Arc<NeedleState>,
}
impl ClientItem {
    pub const DEFAULT_PROPERTIES: (bool, bool, f32) = (true, false, 1.0);
    pub fn from_json(text: &str) -> Result<Self> {
        Self::from_json_with_base(text, "minecraft:item/missing")
    }
    /// Decode a `models/item/*.json` file's text, whose own model id is `base`.
    pub fn from_json_with_base(text: &str, base: &str) -> Result<Self> {
        let value: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(text))?;
        Self::decode_with_base(&value, base)
    }
    /// Decode a `models/item/*.json` file whose id is `base`: only
    /// `overrides` is read here; `parent`, `textures`, `display` and
    /// `elements` belong to the baked block model.
    pub fn decode_with_base(value: &Value, base: &str) -> Result<Self> {
        let m = object(value)?;
        let overrides = match get(m, "overrides") {
            None => Vec::new(),
            Some(v) => list(v)?
                .iter()
                .map(|o| {
                    let o = object(o)?;
                    let predicates = object(required(o, "predicate")?)?
                        .iter()
                        .map(|(k, v)| Ok((identifier(k)?, float(v)?)))
                        .collect::<Result<Vec<_>>>()?;
                    Ok(ItemOverride {
                        model: identifier(&gson_string(required(o, "model")?)?)?,
                        predicates,
                    })
                })
                .collect::<Result<_>>()?,
        };
        Ok(Self {
            base: base.to_owned(),
            overrides,
            hand_animation_on_swap: true,
            oversized_in_gui: false,
            swap_animation_scale: 1.0,
            time: Arc::default(),
            compass: Arc::default(),
        })
    }
    pub fn decode(value: &Value) -> Result<Self> {
        Self::decode_with_base(value, "minecraft:item/missing")
    }
    /// Every model resource id the tree can ask for: the base, then the overrides'.
    pub fn dependencies(&self, out: &mut Vec<String>) {
        out.push(self.base.clone());
        out.extend(self.overrides.iter().map(|o| o.model.clone()));
    }
}
/// `Mth.positiveModulo(float, float)`.
pub fn positive_modulo(input: f32, modulus: f32) -> f32 {
    (input % modulus + modulus) % modulus
}
/// The mutable state a baked `compass` or `time` property keeps.
#[derive(Debug, Default)]
pub struct NeedleState(Mutex<[Wobbler; 2]>);
impl Clone for NeedleState {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for NeedleState {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// A `CompassItemPropertyFunction$CompassWobble` (and the clock's anonymous
/// wobble in `ItemProperties$1`, same shape with a 0.9 damping): the needle
/// chases its target by a tenth of the wrapped delta per tick, damped.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wobbler {
    pub rotation: f32,
    pub delta_rotation: f32,
    pub last_update_tick: i64,
}
impl Wobbler {
    pub fn should_update(&self, tick: i64) -> bool {
        self.last_update_tick != tick
    }
    pub fn update(&mut self, factor: f32, tick: i64, target_rotation: f32) {
        self.last_update_tick = tick;
        let temp = positive_modulo(target_rotation - self.rotation + 0.5, 1.0) - 0.5;
        self.delta_rotation += temp * 0.1;
        self.delta_rotation *= factor;
        self.rotation = positive_modulo(self.rotation + self.delta_rotation, 1.0);
    }
}

/// `TrimMaterial.itemModelIndex`, by trim material id
/// (`data/minecraft/trim_material/*.json` in the 1.21.3 server jar).
const TRIM_MODEL_INDEX: [(&str, f32); 10] = [
    ("minecraft:quartz", 0.1),
    ("minecraft:iron", 0.2),
    ("minecraft:netherite", 0.3),
    ("minecraft:redstone", 0.4),
    ("minecraft:copper", 0.5),
    ("minecraft:gold", 0.6),
    ("minecraft:emerald", 0.7),
    ("minecraft:diamond", 0.8),
    ("minecraft:lapis", 0.9),
    ("minecraft:amethyst", 1.0),
];

/// `SpawnEggItem`'s background and highlight colours, by egg item id
/// (`Items` in the 1.21.3 server jar: each `SpawnEggItem` constructor takes
/// the entity type and the two colours; extracted in registration order).
const SPAWN_EGG_COLORS: [(&str, (i32, i32)); 81] = [
    ("minecraft:armadillo_spawn_egg", (11366765, 8538184)),
    ("minecraft:allay_spawn_egg", (56063, 44543)),
    ("minecraft:axolotl_spawn_egg", (16499171, 10890612)),
    ("minecraft:bat_spawn_egg", (4996656, 986895)),
    ("minecraft:bee_spawn_egg", (15582019, 4400155)),
    ("minecraft:blaze_spawn_egg", (16167425, 16775294)),
    ("minecraft:bogged_spawn_egg", (9084018, 3231003)),
    ("minecraft:breeze_spawn_egg", (11506911, 9529055)),
    ("minecraft:cat_spawn_egg", (15714446, 9794134)),
    ("minecraft:camel_spawn_egg", (16565097, 13341495)),
    ("minecraft:cave_spider_spawn_egg", (803406, 11013646)),
    ("minecraft:chicken_spawn_egg", (10592673, 16711680)),
    ("minecraft:cod_spawn_egg", (12691306, 15058059)),
    ("minecraft:cow_spawn_egg", (4470310, 10592673)),
    ("minecraft:creeper_spawn_egg", (894731, 0)),
    ("minecraft:dolphin_spawn_egg", (2243405, 16382457)),
    ("minecraft:donkey_spawn_egg", (5457209, 8811878)),
    ("minecraft:drowned_spawn_egg", (9433559, 7969893)),
    ("minecraft:elder_guardian_spawn_egg", (13552826, 7632531)),
    ("minecraft:ender_dragon_spawn_egg", (1842204, 14711290)),
    ("minecraft:enderman_spawn_egg", (1447446, 0)),
    ("minecraft:endermite_spawn_egg", (1447446, 7237230)),
    ("minecraft:evoker_spawn_egg", (9804699, 1973274)),
    ("minecraft:fox_spawn_egg", (14005919, 13396256)),
    ("minecraft:frog_spawn_egg", (13661252, 16762748)),
    ("minecraft:ghast_spawn_egg", (16382457, 12369084)),
    ("minecraft:glow_squid_spawn_egg", (611926, 8778172)),
    ("minecraft:goat_spawn_egg", (10851452, 5589310)),
    ("minecraft:guardian_spawn_egg", (5931634, 15826224)),
    ("minecraft:hoglin_spawn_egg", (13004373, 6251620)),
    ("minecraft:horse_spawn_egg", (12623485, 15656192)),
    ("minecraft:husk_spawn_egg", (7958625, 15125652)),
    ("minecraft:iron_golem_spawn_egg", (14405058, 7643954)),
    ("minecraft:llama_spawn_egg", (12623485, 10051392)),
    ("minecraft:magma_cube_spawn_egg", (3407872, 16579584)),
    ("minecraft:mooshroom_spawn_egg", (10489616, 12040119)),
    ("minecraft:mule_spawn_egg", (1769984, 5321501)),
    ("minecraft:ocelot_spawn_egg", (15720061, 5653556)),
    ("minecraft:panda_spawn_egg", (15198183, 1776418)),
    ("minecraft:parrot_spawn_egg", (894731, 16711680)),
    ("minecraft:phantom_spawn_egg", (4411786, 8978176)),
    ("minecraft:pig_spawn_egg", (15771042, 14377823)),
    ("minecraft:piglin_spawn_egg", (10051392, 16380836)),
    ("minecraft:piglin_brute_spawn_egg", (5843472, 16380836)),
    ("minecraft:pillager_spawn_egg", (5451574, 9804699)),
    ("minecraft:polar_bear_spawn_egg", (15658718, 14014157)),
    ("minecraft:pufferfish_spawn_egg", (16167425, 3654642)),
    ("minecraft:rabbit_spawn_egg", (10051392, 7555121)),
    ("minecraft:ravager_spawn_egg", (7697520, 5984329)),
    ("minecraft:salmon_spawn_egg", (10489616, 951412)),
    ("minecraft:sheep_spawn_egg", (15198183, 16758197)),
    ("minecraft:shulker_spawn_egg", (9725844, 5060690)),
    ("minecraft:silverfish_spawn_egg", (7237230, 3158064)),
    ("minecraft:skeleton_spawn_egg", (12698049, 4802889)),
    ("minecraft:skeleton_horse_spawn_egg", (6842447, 15066584)),
    ("minecraft:slime_spawn_egg", (5349438, 8306542)),
    ("minecraft:sniffer_spawn_egg", (8855049, 2468720)),
    ("minecraft:snow_golem_spawn_egg", (14283506, 8496292)),
    ("minecraft:spider_spawn_egg", (3419431, 11013646)),
    ("minecraft:squid_spawn_egg", (2243405, 7375001)),
    ("minecraft:stray_spawn_egg", (6387319, 14543594)),
    ("minecraft:strider_spawn_egg", (10236982, 5065037)),
    ("minecraft:tadpole_spawn_egg", (7164733, 1444352)),
    ("minecraft:trader_llama_spawn_egg", (15377456, 4547222)),
    ("minecraft:tropical_fish_spawn_egg", (15690005, 16775663)),
    ("minecraft:turtle_spawn_egg", (15198183, 44975)),
    ("minecraft:vex_spawn_egg", (8032420, 15265265)),
    ("minecraft:villager_spawn_egg", (5651507, 12422002)),
    ("minecraft:vindicator_spawn_egg", (9804699, 2580065)),
    ("minecraft:wandering_trader_spawn_egg", (4547222, 15377456)),
    ("minecraft:warden_spawn_egg", (1001033, 3790560)),
    ("minecraft:witch_spawn_egg", (3407872, 5349438)),
    ("minecraft:wither_spawn_egg", (1315860, 5075616)),
    ("minecraft:wither_skeleton_spawn_egg", (1315860, 4672845)),
    ("minecraft:wolf_spawn_egg", (14144467, 13545366)),
    ("minecraft:zoglin_spawn_egg", (13004373, 15132390)),
    ("minecraft:creaking_spawn_egg", (6250335, 16545810)),
    ("minecraft:zombie_spawn_egg", (44975, 7969893)),
    ("minecraft:zombie_horse_spawn_egg", (3232308, 9945732)),
    ("minecraft:zombie_villager_spawn_egg", (5651507, 7969893)),
    ("minecraft:zombified_piglin_spawn_egg", (15373203, 5009705)),
];

// ---------------------------------------------------------------------------
// Stacks and the world around them
// ---------------------------------------------------------------------------

/// The item components a stack carries: a prototype plus an explicit patch
/// (`None` removes a prototype component).
pub type Components = BTreeMap<String, Value>;

/// A stack's components read in place: its patch first, then its item's defaults. Reading one copies
/// nothing, where [`ItemModels::components`] clones the defaults for a stack with a patch (an enchanted
/// sword's are a few dozen JSON values, on every draw of it).
#[derive(Clone, Copy)]
pub struct ComponentsView<'a> {
    prototype: &'a Components,
    patch: &'a BTreeMap<String, Option<Value>>,
}

impl<'a> ComponentsView<'a> {
    pub fn get(&self, key: &str) -> Option<&'a Value> {
        match self.patch.get(key) {
            Some(patched) => patched.as_ref(),
            None => self.prototype.get(key),
        }
    }
    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    /// Components with no patch: `components` as they are.
    pub fn of(components: &'a Components) -> Self {
        static NO_PATCH: BTreeMap<String, Option<Value>> = BTreeMap::new();
        Self {
            prototype: components,
            patch: &NO_PATCH,
        }
    }
    /// The merged map, for what needs one whole.
    pub fn to_map(&self) -> Components {
        let mut out = self.prototype.clone();
        for (key, value) in self.patch {
            match value {
                Some(v) => out.insert(key.clone(), v.clone()),
                None => out.remove(key),
            };
        }
        out
    }
}

/// An item stack as the resolver reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackView {
    pub item: String,
    pub count: i32,
    pub patch: BTreeMap<String, Option<Value>>,
}
impl StackView {
    pub fn new(item: &str, count: i32) -> Self {
        Self {
            item: item.to_owned(),
            count,
            patch: BTreeMap::new(),
        }
    }
}

/// `ArmorTrim`/`LodestoneTracker`-style positions are plain data.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalPos {
    pub dimension: String,
    pub pos: [i32; 3],
}
/// The living entity holding the item (`ItemOwner`).
#[derive(Clone, Debug, Default)]
pub struct OwnerState {
    pub position: [f64; 3],
    pub visual_rotation_y_degrees: f32,
    pub entity_type: String,
    pub main_arm_left: bool,
    /// `isUsingItem() && getUseItem() == stack`.
    pub using_this_item: bool,
    pub use_item_remaining_ticks: i32,
    /// `stack.getUseDuration(owner)`.
    pub use_duration: i32,
    /// `CrossbowItem.getChargeDuration(stack, owner)`.
    pub crossbow_charge_duration: i32,
    pub fishing_cast_with_this_item: bool,
    pub is_selected: bool,
    pub is_carried: bool,
    pub is_view_entity: bool,
    pub team_color: Option<i32>,
    /// `ItemCooldowns.getCooldownPercent(stack, 0)`.
    pub cooldown_percent: f32,
    pub is_local_player: bool,
    pub last_death_location: Option<GlobalPos>,
}
/// The `ClientLevel` an item is drawn in.
#[derive(Clone, Debug, Default)]
pub struct LevelState {
    pub dimension: String,
    pub game_time: i64,
    /// `EnvironmentAttributes.SUN_ANGLE` at the owner, in degrees.
    pub sun_angle: f32,
    /// `EnvironmentAttributes.MOON_PHASE` index at the owner.
    pub moon_phase: i32,
    pub respawn: Option<GlobalPos>,
    /// `tickRateManager().runsNormally()`.
    pub runs_normally: bool,
    /// `dimensionType().natural()`: the overworld only, in vanilla.
    pub natural: bool,
}
/// Everything about the surroundings that is not in the stack.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    pub display: DisplayContext,
    pub owner: Option<&'a OwnerState>,
    pub level: Option<&'a LevelState>,
    pub seed: i32,
}

/// Host services the resolver cannot derive from data alone.
pub trait ItemEnv {
    /// A mod's namespaced override predicate, false when no mod supplies it:
    /// 1 when the mod says the predicate holds, else 0. An unregistered
    /// vanilla property is not this: it evaluates to negative infinity
    /// (`BakedOverrides.findOverride` stores -Infinity for it), so no
    /// override naming it can match.
    fn item_model_property(&self, _property: &str, _stack: &StackView) -> bool {
        false
    }
    /// `PotionContents.getColorOr` for the potion/effects part: the mixed
    /// effect colour, or `None` when the contents have no visible effects.
    fn potion_effect_color(&self, _potion_contents: &Value) -> Option<i32> {
        None
    }
    /// `GrassColor.get(temperature, downfall)`.
    fn grass_color(&self, _temperature: f64, _downfall: f64) -> i32 {
        -65281
    }
    /// `BundleItem.getFullnessDisplay`.
    fn bundle_fullness(&self, _stack: &StackView, _components: &Components) -> f32 {
        0.0
    }
    /// A random float for the clock in a non-natural dimension and the
    /// spinning compass (`Math.random()`).
    fn random_float(&self) -> f32 {
        0.0
    }
}
/// An [`ItemEnv`] with the trait defaults.
pub struct NoEnv;
impl ItemEnv for NoEnv {}

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoilType {
    None,
    Standard,
    Special,
}
#[derive(Clone, Debug, PartialEq)]
pub enum LayerContent {
    /// A cuboid model resource, baked by [`crate::item_bake`].
    Model { model: String },
    /// `MissingItemModel`.
    Missing,
    Special {
        base: String,
        model: SpecialModel,
        /// What `extractArgument` reads from the stack.
        argument: Value,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub content: LayerContent,
    pub tints: Vec<i32>,
    pub foil: FoilType,
    pub transform: Mat4,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResolvedItem {
    pub layers: Vec<Layer>,
    pub oversized_in_gui: bool,
}

/// All item definitions and the default components of every item.
#[derive(Default)]
pub struct ItemModels {
    pub definitions: BTreeMap<String, ClientItem>,
    pub prototypes: BTreeMap<String, Components>,
}

impl ItemModels {
    /// The stack's components: its item's defaults with the stack's patch on top. A stack
    /// with no patch (most stacks a screen draws) borrows the defaults instead of copying them.
    pub fn components(&self, stack: &StackView) -> std::borrow::Cow<'_, Components> {
        static NONE: Components = BTreeMap::new();
        let prototype = self.prototypes.get(&stack.item).unwrap_or(&NONE);
        if stack.patch.is_empty() {
            return std::borrow::Cow::Borrowed(prototype);
        }
        std::borrow::Cow::Owned(self.components_view(stack).to_map())
    }
    /// The stack's components, read in place (see [`ComponentsView`]).
    pub fn components_view<'a>(&'a self, stack: &'a StackView) -> ComponentsView<'a> {
        static NONE: Components = BTreeMap::new();
        ComponentsView {
            prototype: self.prototypes.get(&stack.item).unwrap_or(&NONE),
            patch: &stack.patch,
        }
    }
    /// Resolves a stack's item-model layers for the hand.
    pub fn resolve(&self, stack: &StackView, ctx: &Context, env: &dyn ItemEnv) -> ResolvedItem {
        let mut out = ResolvedItem::default();
        if stack.count > 0 && stack.item != "minecraft:air" {
            self.append_layers(&mut out, stack, ctx, env);
        }
        out
    }
    /// Appends the stack's item-model layers to the resolved item.
    pub fn append_layers(
        &self,
        out: &mut ResolvedItem,
        stack: &StackView,
        ctx: &Context,
        env: &dyn ItemEnv,
    ) {
        let components = self.components_view(stack);
        let Some(Value::String(model_id)) = components.get("minecraft:item_model") else {
            return;
        };
        let id = identifier(model_id).unwrap_or_else(|_| model_id.clone());
        let definition = self.definitions.get(&id);
        out.oversized_in_gui = definition.is_some_and(|d| d.oversized_in_gui);
        let mut state = Resolve {
            stack,
            components,
            ctx,
            env,
        };
        match definition {
            Some(d) => state.override_layer(out, d),
            None => state.missing(out, &Mat4::IDENTITY),
        }
    }
    /// Whether swapping to this stack plays the hand-swap animation.
    pub fn hand_animation_on_swap(&self, stack: &StackView) -> bool {
        self.properties(stack).0
    }
    /// The hand-swap animation's scale for this stack.
    pub fn swap_animation_scale(&self, stack: &StackView) -> f32 {
        self.properties(stack).2
    }
    fn properties(&self, stack: &StackView) -> (bool, bool, f32) {
        match self.components_view(stack).get("minecraft:item_model") {
            Some(Value::String(id)) => identifier(id)
                .ok()
                .and_then(|id| self.definitions.get(&id))
                .map_or(ClientItem::DEFAULT_PROPERTIES, |d| {
                    (
                        d.hand_animation_on_swap,
                        d.oversized_in_gui,
                        d.swap_animation_scale,
                    )
                }),
            _ => ClientItem::DEFAULT_PROPERTIES,
        }
    }
}

struct Resolve<'a> {
    stack: &'a StackView,
    components: ComponentsView<'a>,
    ctx: &'a Context<'a>,
    env: &'a dyn ItemEnv,
}

impl Resolve<'_> {
    fn component(&self, key: &str) -> Option<&Value> {
        self.components.get(key)
    }
    fn has_foil(&self) -> bool {
        if let Some(v) = self.component("minecraft:enchantment_glint_override") {
            return v.as_bool().unwrap_or(false);
        }
        let enchanted = self
            .component("minecraft:enchantments")
            .is_some_and(enchantments_present);
        enchanted
            || (self.stack.item == "minecraft:compass"
                && self.component("minecraft:lodestone_tracker").is_some())
    }
    fn damageable(&self) -> bool {
        self.component("minecraft:max_damage").is_some()
            && self.component("minecraft:unbreakable").is_none()
            && self.component("minecraft:damage").is_some()
    }
    fn max_damage(&self) -> i32 {
        self.component("minecraft:max_damage")
            .and_then(|v| int(v).ok())
            .unwrap_or(0)
    }
    fn damage_value(&self) -> i32 {
        let d = self
            .component("minecraft:damage")
            .and_then(|v| int(v).ok())
            .unwrap_or(0);
        // `Mth.clamp(int, 0, max)`
        if d < 0 { 0 } else { d.min(self.max_damage()) }
    }
    fn missing(&self, out: &mut ResolvedItem, transform: &Mat4) {
        out.layers.push(Layer {
            content: LayerContent::Missing,
            tints: Vec::new(),
            foil: FoilType::None,
            transform: *transform,
        });
    }
    /// `BakedOverrides.findOverride`: the last override whose every
    /// predicate holds (the evaluated property is at least the threshold),
    /// in file order (the baked array is built from the end of the JSON
    /// list), else the base model. Properties are evaluated once each, as vanilla
    /// evaluates the distinct properties up front; an unregistered property
    /// evaluates to negative infinity and can never match. The layer is the
    /// chosen block model, with the display transform the baked model
    /// carries (`layer_matrix`), so the transform here is identity.
    fn override_layer(&mut self, out: &mut ResolvedItem, definition: &ClientItem) {
        let mut values: BTreeMap<String, f32> = BTreeMap::new();
        let mut chosen = definition.base.as_str();
        for override_ in &definition.overrides {
            // `BakedOverride.test`: every matcher must hold; `fcmpg` makes
            // NaN fail the comparison.
            let mut holds = true;
            for (id, threshold) in &override_.predicates {
                let v = *values
                    .entry(id.clone())
                    .or_insert_with(|| self.property(id, definition).unwrap_or(f32::NEG_INFINITY));
                if !(v >= *threshold) {
                    holds = false;
                    break;
                }
            }
            if holds {
                // `BakedOverrides` builds its array from the end of the JSON
                // list, so `findOverride` returns the LAST matching override
                // in file order, not the first.
                chosen = &override_.model;
            }
        }
        let foil = if self.has_foil() {
            if matches!(self.stack.item.as_str(), "minecraft:clock") || self.item_in_compass_tag() {
                FoilType::Special
            } else {
                FoilType::Standard
            }
        } else {
            FoilType::None
        };
        out.layers.push(Layer {
            content: LayerContent::Model {
                model: chosen.to_owned(),
            },
            tints: self.item_tints(),
            foil,
            transform: Mat4::IDENTITY,
        });
    }
    fn item_in_compass_tag(&self) -> bool {
        // `ItemTags.COMPASSES`: the compass and the recovery compass.
        matches!(
            self.stack.item.as_str(),
            "minecraft:compass" | "minecraft:recovery_compass"
        )
    }
    /// `ItemProperties.getProperty`, then `call` (clamped to 0..1, except
    /// `custom_model_data` which is unclamped): `None` when no property is
    /// registered for this stack and id.
    fn property(&mut self, id: &str, definition: &ClientItem) -> Option<f32> {
        let owner = self.ctx.owner;
        let clamped = |v: f32| clamp(v, 0.0, 1.0);
        // `damage` and `damaged` are special-cased to the damageable stacks.
        if self.max_damage() > 0 {
            match id {
                "minecraft:damage" => {
                    return Some(clamped(
                        self.damage_value() as f32 / self.max_damage() as f32,
                    ));
                }
                "minecraft:damaged" => {
                    return Some(if self.damage_value() > 0 { 1.0 } else { 0.0 });
                }
                _ => {}
            }
        }
        let unclamped = match id {
            "minecraft:lefthanded" => {
                owner.map_or(0.0, |o| if o.main_arm_left { 1.0 } else { 0.0 })
            }
            "minecraft:cooldown" => owner.map_or(0.0, |o| o.cooldown_percent),
            "minecraft:trim_type" => self.trim_model_index().unwrap_or(f32::NEG_INFINITY),
            "minecraft:broken" => {
                if self.damageable() && self.damage_value() >= self.max_damage() - 1 {
                    1.0
                } else {
                    0.0
                }
            }
            "minecraft:custom_model_data" => {
                // 1.21.3's `CustomModelData` is a single int, not the
                // 1.21.4 floats/flags/strings/colors form. Vanilla reads it
                // with `getOrDefault(CUSTOM_MODEL_DATA, DEFAULT)`, so a
                // stack without the component evaluates to 0, not "no
                // property" (`ItemProperties.lambda$static$7`).
                return match self.component("minecraft:custom_model_data") {
                    None => Some(0.0),
                    Some(v) => int(v).ok().map(|v| v as f32),
                };
            }
            "minecraft:pull" => match self.stack.item.as_str() {
                "minecraft:bow" => {
                    if let Some(o) = owner.filter(|o| o.using_this_item) {
                        (o.use_duration - o.use_item_remaining_ticks) as f32 / 20.0
                    } else {
                        0.0
                    }
                }
                "minecraft:crossbow" => {
                    if self.is_charged() {
                        0.0
                    } else if let Some(o) = owner {
                        (o.use_duration - o.use_item_remaining_ticks) as f32
                            / o.crossbow_charge_duration.max(1) as f32
                    } else {
                        0.0
                    }
                }
                _ => return None,
            },
            "minecraft:brushing" => {
                if self.stack.item != "minecraft:brush" {
                    return None;
                }
                if let Some(o) = owner.filter(|o| o.using_this_item) {
                    (o.use_item_remaining_ticks % 10) as f32 / 10.0
                } else {
                    0.0
                }
            }
            "minecraft:pulling" => match self.stack.item.as_str() {
                "minecraft:bow" => owner.map_or(0.0, |o| if o.using_this_item { 1.0 } else { 0.0 }),
                "minecraft:crossbow" => {
                    if owner.is_some_and(|o| o.using_this_item) && !self.is_charged() {
                        1.0
                    } else {
                        0.0
                    }
                }
                _ => return None,
            },
            "minecraft:filled" => {
                if !self.stack.item.ends_with("_bundle") && self.stack.item != "minecraft:bundle" {
                    return None;
                }
                self.env
                    .bundle_fullness(self.stack, &self.components.to_map())
            }
            "minecraft:time" => {
                if self.stack.item != "minecraft:clock" {
                    return None;
                }
                return Some(clamped(self.clock_value(definition)));
            }
            "minecraft:angle" => {
                return match self.stack.item.as_str() {
                    "minecraft:compass" | "minecraft:recovery_compass" => {
                        Some(clamped(self.compass_value(definition)))
                    }
                    _ => None,
                };
            }
            "minecraft:charged" => {
                if self.stack.item != "minecraft:crossbow" {
                    return None;
                }
                if self.is_charged() { 1.0 } else { 0.0 }
            }
            "minecraft:firework" => {
                if self.stack.item != "minecraft:crossbow" {
                    return None;
                }
                if self.charged_projectiles().is_some_and(|p| {
                    p.iter().any(|t| {
                        t.get("id").and_then(Value::as_str) == Some("minecraft:firework_rocket")
                    })
                }) {
                    1.0
                } else {
                    0.0
                }
            }
            "minecraft:cast" => {
                if self.stack.item != "minecraft:fishing_rod" {
                    return None;
                }
                // `FishingRodItem`'s cast: the rod in a hand while its hook
                // is out. The tree tracks exactly that rod
                // (`fishing_cast_with_this_item`), which is the same stack
                // in every state vanilla can distinguish.
                owner.map_or(0.0, |o| {
                    if o.fishing_cast_with_this_item {
                        1.0
                    } else {
                        0.0
                    }
                })
            }
            "minecraft:blocking" => {
                if self.stack.item != "minecraft:shield" {
                    return None;
                }
                owner.map_or(0.0, |o| if o.using_this_item { 1.0 } else { 0.0 })
            }
            "minecraft:throwing" => {
                if self.stack.item != "minecraft:trident" {
                    return None;
                }
                owner.map_or(0.0, |o| if o.using_this_item { 1.0 } else { 0.0 })
            }
            "minecraft:level" => {
                if self.stack.item != "minecraft:light" {
                    return None;
                }
                self.block_state_int("level")
                    .map_or(1.0, |v| v as f32 / 16.0)
            }
            "minecraft:tooting" => {
                if self.stack.item != "minecraft:goat_horn" {
                    return None;
                }
                owner.map_or(0.0, |o| if o.using_this_item { 1.0 } else { 0.0 })
            }
            "minecraft:honey_level" => {
                if !matches!(
                    self.stack.item.as_str(),
                    "minecraft:bee_nest" | "minecraft:beehive"
                ) {
                    return None;
                }
                if self.block_state_int("honey_level") == Some(5) {
                    1.0
                } else {
                    0.0
                }
            }
            // A mod's own property, through the host hook.
            other if !other.starts_with("minecraft:") => {
                return Some(if self.env.item_model_property(other, self.stack) {
                    1.0
                } else {
                    0.0
                });
            }
            _ => return None,
        };
        Some(clamped(unclamped))
    }
    /// `TrimMaterial.itemModelIndex` for the stack's trim, or `None` when
    /// the stack has no trim.
    fn trim_model_index(&self) -> Option<f32> {
        let material = self
            .component("minecraft:trim")?
            .get("material")?
            .as_str()?;
        let material = identifier(material).ok()?;
        TRIM_MODEL_INDEX
            .iter()
            .find(|(id, _)| *id == material)
            .map(|(_, index)| *index)
    }
    fn is_charged(&self) -> bool {
        self.charged_projectiles().is_some_and(|p| !p.is_empty())
    }
    fn charged_projectiles(&self) -> Option<&Vec<Value>> {
        self.component("minecraft:charged_projectiles")
            .and_then(Value::as_array)
    }
    /// A `block_state` component's integer property (`BlockItemStateProperties`),
    /// read through the `properties` wrapper or flat.
    fn block_state_int(&self, name: &str) -> Option<i32> {
        let state = self.component("minecraft:block_state")?;
        let props = state.get("properties").unwrap_or(state);
        props.get(name).and_then(|v| {
            v.as_str()
                .and_then(|s| s.parse().ok())
                .or_else(|| int(v).ok())
        })
    }
    /// `ItemProperties$1.unclampedCall` (the clock's `time`): the day time in
    /// a natural dimension, else a random value, through the wobble.
    fn clock_value(&mut self, definition: &ClientItem) -> f32 {
        let (Some(level), Some(_owner)) = (self.ctx.level, self.ctx.owner) else {
            return 0.0;
        };
        let target = if level.natural {
            level.sun_angle / 360.0
        } else {
            self.env.random_float()
        };
        let mut wobblers = definition.time.0.lock().unwrap_or_else(|e| e.into_inner());
        let w = &mut wobblers[0];
        if w.should_update(level.game_time) {
            w.update(0.9, level.game_time, target);
        }
        w.rotation
    }
    /// `CompassItemPropertyFunction.unclampedCall` (the `angle` property).
    fn compass_value(&mut self, definition: &ClientItem) -> f32 {
        let (Some(owner), Some(level)) = (self.ctx.owner, self.ctx.level) else {
            return 0.0;
        };
        let target_pos: Option<GlobalPos> = match self.stack.item.as_str() {
            "minecraft:recovery_compass" => owner.last_death_location.clone(),
            _ => self
                .component("minecraft:lodestone_tracker")
                .and_then(|t| t.get("target"))
                .and_then(|t| {
                    Some(GlobalPos {
                        dimension: identifier(t.get("dimension")?.as_str()?).ok()?,
                        pos: {
                            let p = t.get("pos")?.as_array()?;
                            [
                                int(p.first()?).ok()?,
                                int(p.get(1)?).ok()?,
                                int(p.get(2)?).ok()?,
                            ]
                        },
                    })
                })
                .or(level.respawn.clone()),
        };
        let valid = target_pos.as_ref().filter(|t| {
            t.dimension == level.dimension && {
                let c = [
                    f64::from(t.pos[0]) + 0.5,
                    f64::from(t.pos[1]) + 0.5,
                    f64::from(t.pos[2]) + 0.5,
                ];
                let d = [
                    c[0] - owner.position[0],
                    c[1] - owner.position[1],
                    c[2] - owner.position[2],
                ];
                // `BlockPos.distToCenterSqr(position) >= 1.0E-5`
                let dist = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                dist >= f64::from(1.0E-5_f32)
            }
        });
        let mut wobblers = definition
            .compass
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let game_time = level.game_time;
        let Some(target) = valid else {
            // `getRandomlySpinningRotation`
            let no_target = &mut wobblers[1];
            if no_target.should_update(game_time) {
                let r = self.env.random_float();
                no_target.update(0.8, game_time, r);
            }
            let hash = self.ctx.seed.wrapping_mul(1_327_217_883);
            let rotation = no_target.rotation + hash as f32 / 2.147_483_6E9;
            return positive_modulo(rotation, 1.0);
        };
        let center = [
            f64::from(target.pos[0]) + 0.5,
            f64::from(target.pos[2]) + 0.5,
        ];
        let angle_to_target = ((center[1] - owner.position[2]).atan2(center[0] - owner.position[0])
            / f64::from(std::f32::consts::PI * 2.0)) as f32;
        let owner_y = positive_modulo(owner.visual_rotation_y_degrees / 360.0, 1.0);
        let rotation = if owner.is_local_player && level.runs_normally {
            let w = &mut wobblers[0];
            if w.should_update(game_time) {
                w.update(0.8, game_time, 0.5 - (owner_y - 0.25));
            }
            angle_to_target + w.rotation
        } else {
            0.5 - (owner_y - 0.25 - angle_to_target)
        };
        positive_modulo(rotation, 1.0)
    }
    /// `ItemColors.createDefault`: the tint per quad tint index, from the
    /// item (1.21.3 models carry no tints). An entry of -1 is no tint; the
    /// draw reads what the index asks for and falls back to -1 past the end.
    fn item_tints(&self) -> Vec<i32> {
        let item = self.stack.item.as_str();
        // Leather armour and the horse armour: `DyedItemColor`, default 0xA06540.
        if matches!(
            item,
            "minecraft:leather_helmet"
                | "minecraft:leather_chestplate"
                | "minecraft:leather_leggings"
                | "minecraft:leather_boots"
                | "minecraft:leather_horse_armor"
        ) {
            return vec![self.dyed_color(-6_265_536)];
        }
        if item == "minecraft:wolf_armor" {
            return vec![-1, self.dyed_color(0)];
        }
        // Tall grass and large ferns: `GrassColor.get(0.5, 1.0)`.
        if matches!(item, "minecraft:tall_grass" | "minecraft:large_fern") {
            return vec![self.env.grass_color(0.5, 1.0)];
        }
        if item == "minecraft:firework_star" {
            return vec![-1, self.firework_color()];
        }
        if matches!(
            item,
            "minecraft:potion"
                | "minecraft:splash_potion"
                | "minecraft:lingering_potion"
                | "minecraft:tipped_arrow"
        ) {
            return vec![self.potion_color()];
        }
        if let Some((bg, hi)) = SPAWN_EGG_COLORS
            .iter()
            .find(|(id, _)| *id == item)
            .map(|(_, colors)| *colors)
        {
            return vec![opaque(bg), opaque(hi)];
        }
        // Grass, short grass and ferns: `BlockColors` delegates to
        // `GrassColor.getDefaultColor()`, i.e. `GrassColor.get(0.5, 1.0)`.
        if matches!(
            item,
            "minecraft:grass_block" | "minecraft:short_grass" | "minecraft:fern"
        ) {
            return vec![self.env.grass_color(0.5, 1.0)];
        }
        // Oak, jungle, acacia and dark-oak leaves, and vines: `BlockColors`
        // delegates to `FoliageColor.getDefaultColor()` (level is null
        // for an item tint).
        if matches!(
            item,
            "minecraft:oak_leaves"
                | "minecraft:jungle_leaves"
                | "minecraft:acacia_leaves"
                | "minecraft:dark_oak_leaves"
                | "minecraft:vine"
        ) {
            return vec![-12_012_264];
        }
        if item == "minecraft:spruce_leaves" {
            // `FoliageColor.getEvergreenColor()`.
            return vec![-10_380_959];
        }
        if item == "minecraft:birch_leaves" {
            // `FoliageColor.getBirchColor()`.
            return vec![-8_345_771];
        }
        if item == "minecraft:lily_pad" {
            // `BlockColors`' lily-pad tint with a null level: -9_321_636
            // (the in-world -14_647_248 only applies with a level).
            return vec![-9_321_636];
        }
        if item == "minecraft:mangrove_leaves" {
            // `FoliageColor.getMangroveColor()`.
            return vec![-7_158_200];
        }
        if item == "minecraft:filled_map" {
            // `MapItemColor.getOrDefault(stack, MapItemColor.DEFAULT).rgb()`,
            // opaque; DEFAULT rgb is 4_603_950.
            let color = self
                .component("minecraft:map_color")
                .and_then(|c| c.get("rgb"))
                .and_then(|v| int(v).ok())
                .map_or_else(|| opaque(4_603_950), opaque);
            return vec![-1, color];
        }
        Vec::new()
    }
    /// `DyedItemColor.getOrDefault(stack, default)`.
    fn dyed_color(&self, default: i32) -> i32 {
        self.component("minecraft:dyed_color")
            .and_then(|c| c.get("rgb"))
            .and_then(|v| int(v).ok())
            .unwrap_or(default)
    }
    /// `PotionContents.getColor()`, opaque: the custom colour, else the
    /// mixed effect colour, else the base potion colour 0x385DC6.
    fn potion_color(&self) -> i32 {
        let contents = self.component("minecraft:potion_contents");
        opaque(
            contents
                .and_then(|c| c.get("custom_color"))
                .and_then(|c| int(c).ok())
                .or_else(|| contents.and_then(|c| self.env.potion_effect_color(c)))
                .unwrap_or(-13_083_194),
        )
    }
    /// `ItemColors`' firework-star tint: the explosion colours' channel
    /// average, or 0x8A8A8A when the star has none.
    fn firework_color(&self) -> i32 {
        let colors: Vec<i32> = self
            .component("minecraft:firework_explosion")
            .and_then(|e| e.get("colors"))
            .and_then(Value::as_array)
            .map(|c| c.iter().filter_map(|v| int(v).ok()).collect())
            .unwrap_or_default();
        match colors.len() {
            0 => -7_697_782,
            1 => opaque(colors[0]),
            n => {
                let n = n as i32;
                let sum = |shift: u32| -> i32 {
                    colors.iter().map(|c| (c >> shift) & 255).sum::<i32>() / n
                };
                argb(255, sum(16), sum(8), sum(0))
            }
        }
    }
}

/// `Mth.clamp(float, min, max)` with `Math.min`'s NaN propagation.
fn clamp(v: f32, min: f32, max: f32) -> f32 {
    if v < min { min } else { java_min(v, max) }
}
fn java_min(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        a
    } else if b.is_nan() {
        b
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() { a } else { b }
    } else if a < b {
        a
    } else {
        b
    }
}
fn enchantments_present(v: &Value) -> bool {
    // `ItemEnchantments` is a level map, optionally wrapped as {"levels": {...}}.
    let map = v.get("levels").unwrap_or(v);
    map.as_object().is_some_and(|m| !m.is_empty())
}

#[cfg(test)]
mod tests;
