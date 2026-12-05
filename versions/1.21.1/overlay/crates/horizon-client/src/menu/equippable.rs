//! `LivingEntity.getEquipmentSlotForItem` in 1.21.1: the slot comes from the
//! item's class (`Equipable` — armor, elytra, shield, wearable blocks), never
//! from a per-stack component. `DataComponents.EQUIPPABLE` and the `Equippable`
//! record (with `allowedEntities` and `LivingEntity.isEquippableInSlot`) do
//! not exist in 1.21.1; they are 1.21.2's.
use super::{Env, Menu};
use crate::items::ItemStack;
use std::collections::HashSet;

/// A stack's equippable slot, from its item's default: `Equipable`'s slot
/// (`allowed` is always none in 1.21.1 data — no such restriction exists).
pub(super) struct Equippable {
    pub slot: String,
    allowed: Option<HashSet<String>>,
}

impl Equippable {
    /// Whether `entity` may wear this. Always true in 1.21.1, which has no
    /// `allowedEntities` restriction; the set only exists in 1.21.2 data.
    pub fn allows(&self, entity: &str) -> bool {
        self.allowed.as_ref().is_none_or(|a| a.contains(entity))
    }
}

impl Menu {
    /// `LivingEntity.getEquipmentSlotForItem`: the item's default slot
    /// (`Equipable.getEquipmentSlot`), or none when the item is not equipable.
    /// A stack never carries its own slot in 1.21.1.
    pub(super) fn equippable(env: &Env, stack: &ItemStack) -> Option<Equippable> {
        let info = env.items.get(&stack.item)?;
        Some(Equippable {
            slot: info.equip_slot.clone()?,
            allowed: info.equip_allowed.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{stack, with_menu};
    use super::super::{Input, Kind};
    use horizon_world::nbt::Tag;

    fn equippable(fields: Vec<(&str, Tag)>) -> Option<crate::items::ItemStack> {
        let mut stone = stack("stone", 1)?;
        stone
            .data_mut()
            .set_other("minecraft:equippable", Some(Tag::compound(fields)));
        Some(stone)
    }

    /// 1.21.1 has no `minecraft:equippable` component: a stack carrying one
    /// (only possible by fabrication) still does not equip — the slot comes
    /// from the item's class alone (`Equipable.get`), and stone is not one.
    #[test]
    fn a_stacks_equippable_component_is_ignored() {
        with_menu(Kind::Inventory, |env, menu| {
            let stone = equippable(vec![("slot", Tag::String("head".into()))]);
            menu.set_slot(env, 9, stone);
            menu.click(env, 9, 0, Input::QuickMove).unwrap();
            assert_eq!(menu.slot(5), None);
            assert!(menu.equipped.is_empty());
        });
    }

    /// The slot comes from the item's default: a shield is `Equipable` with
    /// `OFFHAND` in 1.21.1, so it quick-moves to the off-hand slot.
    #[test]
    fn a_shield_quick_moves_to_the_offhand() {
        with_menu(Kind::Inventory, |env, menu| {
            menu.set_slot(env, 9, stack("shield", 1));
            menu.click(env, 9, 0, Input::QuickMove).unwrap();
            assert_eq!(menu.slot(45).map(|s| &*s.item), Some("minecraft:shield"));
            assert_eq!(menu.slot(9), None);
            assert_eq!(menu.equipped.last().map(|(s, _)| *s), Some("offhand"));
        });
    }
}
