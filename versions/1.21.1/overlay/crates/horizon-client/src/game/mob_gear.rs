//! Enchanting what mobs spawn with (`Mob.populateDefaultEquipmentEnchantments`
//! through the `mob_spawn_equipment` provider) and the raid buffs
//! (`Raider.applyRaidBuffs`).
use super::Game;

#[cfg(test)]
#[path = "drowned_spawn_tests.rs"]
mod drowned_spawn_tests;
use horizon_client::{
    mobs::{
        Species,
        drops::{self, SLOTS},
        finalize::equip_stack,
        gear::{self, ARMOR, MAIN},
        spawner::equipment_table,
    },
    raid::{self, RaiderType},
};
use horizon_core::random::RandomSource;
use horizon_world::{loot::EntityLootParams, nbt::Tag};

/// `EnchantmentsByCostWithDifficulty` of `mob_spawn_equipment`.
const MIN_COST: i32 = 5;
const MAX_COST_SPAN: f32 = 17.0;

/// The mobs that call `populateDefaultEquipmentEnchantments` when they spawn.
fn enchants_spawn_gear(s: Species) -> bool {
    matches!(
        s,
        Species::Zombie
            | Species::Husk
            | Species::Drowned
            | Species::ZombieVillager
            | Species::ZombifiedPiglin
            | Species::Skeleton
            | Species::Stray
            | Species::Bogged
            | Species::Parched
            | Species::Pillager
            | Species::Vindicator
            | Species::Piglin
            | Species::Vex
    )
}
/// `EquipmentUser.resolveSlot` as 1.21.1 defines it: the item's `Equipable`
/// slot, else the main hand. 1.21.1 has no `equippable` data component
/// (`DataComponents.EQUIPPABLE` and the `equipment/Equippable` record arrive
/// in 1.21.2), so the slot comes from the item or block class: `ArmorItem`
/// by type, `ElytraItem` chest, `ShieldItem` offhand, `AbstractSkullBlock`
/// and `EquipableCarvedPumpkinBlock` head, `WoolCarpetBlock` body. A saddle
/// or wolf armour is not `Equipable` in 1.21.1, so it falls through to the
/// main hand like any other item. `None` is the body slot, which no mob of
/// this pass wears (see `mobs::equip::slot_for`).
fn resolve_slot(item: &str) -> Option<&'static str> {
    match item {
        "minecraft:elytra" => Some("chest"),
        "minecraft:shield" => Some("offhand"),
        "minecraft:carved_pumpkin"
        | "minecraft:creeper_head"
        | "minecraft:dragon_head"
        | "minecraft:piglin_head"
        | "minecraft:player_head"
        | "minecraft:skeleton_skull"
        | "minecraft:wither_skeleton_skull"
        | "minecraft:zombie_head" => Some("head"),
        _ => {
            if item.ends_with("_helmet") {
                Some("head")
            } else if item.ends_with("_chestplate") {
                Some("chest")
            } else if item.ends_with("_leggings") {
                Some("legs")
            } else if item.ends_with("_boots") {
                Some("feet")
            } else if item.ends_with("_carpet") && item != "minecraft:moss_carpet" {
                None
            } else {
                Some("mainhand")
            }
        }
    }
}

/// The item a mob holds or wears in an equipment slot.
fn slot_item(m: &horizon_client::mobs::Mob, slot: usize) -> Option<std::sync::Arc<str>> {
    match slot {
        gear::MAIN => m.extra.main_hand.clone(),
        gear::OFF => m.extra.off_hand.clone(),
        gear::HEAD => m.extra.head.clone(),
        gear::CHEST => m.extra.chest.clone(),
        gear::LEGS => m.extra.legs.clone(),
        _ => m.extra.feet.clone(),
    }
}

impl Game<'_> {
    /// `Mob.equip(EquipmentTable)` for a spawner's `equipment`: the loot table
    /// (the mob as `this`, its random sequence) is rolled and each stack goes
    /// in the slot `EquipmentUser.resolveSlot` picks, with the table's drop
    /// chance for that slot.
    pub(super) fn equip_from_table(&mut self, id: u32, table: &Tag) {
        let Some((name, chances)) = equipment_table(table) else {
            return;
        };
        // 1.21.1's `equip` returns before rolling when the table is
        // `BuiltInLootTables.EMPTY`; 1.21.2 drops that guard.
        if name == "minecraft:empty" {
            return;
        };
        let Some(loot) = horizon_client::structure_blocks::loot_data(
            &self.options.resources,
            &self.pack_files(),
        ) else {
            return;
        };
        let Some(m) = self.mobs.iter().find(|m| m.id == id) else {
            return;
        };
        if !loot.has_table(&name) {
            return;
        }
        let params = EntityLootParams {
            this: drops::loot_entity(m, None),
            ..EntityLootParams::default()
        };
        let seed = self.level.seed;
        let stacks = match loot.random_sequence(&name) {
            Some(sequence) => {
                let random = self.rand_sequences.get(sequence, seed);
                loot.roll_entity(&name, random, &params)
            }
            None => loot.roll_entity(&name, &mut self.world.random, &params),
        };
        let mut inserted: Vec<usize> = Vec::new();
        for stack in stacks.iter().filter(|s| !s.is_empty()) {
            // `resolveSlot`: an `Equipable` item goes in its own slot, any
            // other in the main hand, each slot once; the body slot is not
            // a mob slot here, so a carpet is skipped.
            let Some(name) = resolve_slot(&stack.item) else {
                continue;
            };
            let Some(slot) = SLOTS
                .iter()
                .position(|s| *s == name)
                .filter(|s| !inserted.contains(s))
            else {
                continue;
            };
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                equip_stack(m, slot, stack, chances[slot]);
            }
            inserted.push(slot);
        }
    }
    /// `Mob.populateDefaultEquipmentEnchantments`: the weapon one time in
    /// four and each piece of armour one time in two, scaled by the local
    /// difficulty, enchanted as if at an enchanting table of cost 5 to 22.
    pub(super) fn enchant_spawn_equipment(&mut self, id: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == id) else {
            return;
        };
        let species = m.species();
        if !enchants_spawn_gear(species) {
            return;
        }
        let special = self
            .local_difficulty([m.position.x, m.position.y, m.position.z])
            .special();
        self.enchant_slot(id, MAIN, 0.25, special);
        for slot in ARMOR {
            self.enchant_slot(id, slot, 0.5, special);
        }
        // Pillager.enchantSpawnedWeapon: one crossbow in 300 pierces.
        if species == Species::Pillager && self.world.random.next_int_bound(300).unwrap_or(1) == 0 {
            self.enchant_single(id, MAIN, "minecraft:piercing", 1, "minecraft:crossbow");
        }
    }
    /// `Zombie` / `AbstractSkeleton` halloween pumpkin after spawn gear.
    pub(super) fn halloween_spawn_head(&mut self, id: u32) {
        let halloween = horizon_client::mobs::finalize::is_halloween();
        let Some(i) = self.mobs.iter().position(|m| m.id == id) else {
            return;
        };
        let mut random = self.mobs[i].random.clone();
        horizon_client::mobs::finalize::halloween_head(&mut self.mobs[i], &mut random, halloween);
        self.mobs[i].random = random;
    }
    fn enchant_slot(&mut self, id: u32, slot: usize, chance: f32, special: f32) {
        let Some(item) = self
            .mobs
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| slot_item(m, slot))
        else {
            return;
        };
        if self.world.random.next_float() >= chance * special {
            return;
        }
        self.enchant_item(id, slot, &item, special);
    }
    /// `EnchantmentsByCostWithDifficulty.enchant` on the item in a slot.
    pub(super) fn enchant_item(&mut self, id: u32, slot: usize, item: &str, special: f32) {
        let random = &mut self.world.random;
        let top = MIN_COST + (special * MAX_COST_SPAN) as i32;
        let cost = random
            .next_int_between_inclusive(MIN_COST, top)
            .unwrap_or(MIN_COST);
        let e = &world_stations!(self).enchantments;
        let pool = e.tag("minecraft:on_mob_spawn_equipment");
        let picked = e.select(world_items!(self), random, item, cost, pool);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            for (enchantment, level) in picked {
                gear::upgrade(m, slot, &enchantment, level);
            }
        }
    }
    /// A `SingleEnchantment` provider on the item in `slot`, when it is `item`.
    fn enchant_single(&mut self, id: u32, slot: usize, enchantment: &str, level: u32, item: &str) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id)
            && slot_item(m, slot).as_deref() == Some(item)
        {
            gear::upgrade(m, slot, enchantment, level);
        }
    }

    /// `Pillager` / `Vindicator.applyRaidBuffs`: Quick Charge on a fresh
    /// crossbow after waves 3 and 5, Sharpness on a fresh axe.
    pub(super) fn apply_raid_buffs(&mut self, id: u32, kind: RaiderType, wave: i32, odds: f32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else {
            return;
        };
        let enchant = m.random.next_float() <= odds;
        match kind {
            RaiderType::Pillager if enchant => {
                let level = if wave > raid::num_groups(2) {
                    2
                } else if wave > raid::num_groups(1) {
                    1
                } else {
                    0
                };
                if level > 0 {
                    m.extra.set_main_hand(Some("minecraft:crossbow".into()));
                    gear::set(m, MAIN, Vec::new());
                    gear::upgrade(m, MAIN, "minecraft:quick_charge", level);
                }
            }
            RaiderType::Vindicator => {
                m.extra.set_main_hand(Some("minecraft:iron_axe".into()));
                gear::set(m, MAIN, Vec::new());
                if enchant {
                    let level = if wave > raid::num_groups(2) { 2 } else { 1 };
                    gear::upgrade(m, MAIN, "minecraft:sharpness", level);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_vanilla_mobs_enchant_their_spawn_gear() {
        assert!(enchants_spawn_gear(Species::Skeleton));
        assert!(enchants_spawn_gear(Species::Pillager));
        assert!(!enchants_spawn_gear(Species::WitherSkeleton));
        assert!(!enchants_spawn_gear(Species::PiglinBrute));
        assert!(!enchants_spawn_gear(Species::Villager));
    }

    #[test]
    fn resolve_slot_is_the_1_21_1_equipable_rule() {
        // `ArmorItem` by type, `ElytraItem` chest, `ShieldItem` offhand.
        assert_eq!(resolve_slot("minecraft:diamond_helmet"), Some("head"));
        assert_eq!(resolve_slot("minecraft:diamond_chestplate"), Some("chest"));
        assert_eq!(resolve_slot("minecraft:diamond_leggings"), Some("legs"));
        assert_eq!(resolve_slot("minecraft:diamond_boots"), Some("feet"));
        assert_eq!(resolve_slot("minecraft:turtle_helmet"), Some("head"));
        assert_eq!(resolve_slot("minecraft:elytra"), Some("chest"));
        assert_eq!(resolve_slot("minecraft:shield"), Some("offhand"));
        // The blocks that are `Equipable`: skulls and the carved pumpkin
        // head, wool carpets body (which this model does not equip).
        assert_eq!(resolve_slot("minecraft:skeleton_skull"), Some("head"));
        assert_eq!(resolve_slot("minecraft:creeper_head"), Some("head"));
        assert_eq!(resolve_slot("minecraft:carved_pumpkin"), Some("head"));
        assert_eq!(resolve_slot("minecraft:white_carpet"), None);
        assert_eq!(resolve_slot("minecraft:moss_carpet"), Some("mainhand"));
        // Not `Equipable` in 1.21.1: a saddle or wolf armour goes in the hand.
        assert_eq!(resolve_slot("minecraft:saddle"), Some("mainhand"));
        assert_eq!(resolve_slot("minecraft:wolf_armor"), Some("mainhand"));
        // Anything else goes in the main hand: the trial-chamber tables'
        // swords and bows, and the jack o'lantern (not an `Equipable` block).
        assert_eq!(resolve_slot("minecraft:diamond_sword"), Some("mainhand"));
        assert_eq!(resolve_slot("minecraft:bow"), Some("mainhand"));
        assert_eq!(resolve_slot("minecraft:jack_o_lantern"), Some("mainhand"));
    }
}
