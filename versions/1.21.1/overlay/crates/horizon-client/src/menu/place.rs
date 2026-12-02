//! `ServerPlaceRecipe`: what the server does with a recipe book click
//! (`ServerboundPlaceRecipePacket`) in the inventory, crafting table and
//! furnace menus, with `StackedContents`' exact matching of items to
//! ingredients (`RecipePicker`). `tools/test_place_recipe_parity.py`
//! compares every placement with vanilla's.
//!
//! 1.21.1 keeps the available items in an `Int2IntOpenHashMap` keyed by
//! stacking index (the item's registry id), and the picker tries them in
//! ascending stacking-id order (`IntAVLTreeSet`): the order is
//! deterministic, unlike 1.21.2's `Reference2IntOpenHashMap` over item
//! holders, whose iteration order follows identity hash codes and differs
//! between runs. `Stacked` keeps the registry order, or one given (the
//! harness passes the oracle's).
use super::{Env, GRID, Kind, MAIN, Menu, PLAYER, RESULT, split, tidy};
use crate::{
    crafting::{Ingredient, Placement},
    items::ItemStack,
};
use std::{collections::HashMap, sync::Arc};

/// `StackedContents<Holder<Item>>`: item counts in an iteration order.
#[derive(Clone, Debug, Default)]
pub struct Stacked {
    keys: Vec<Arc<str>>,
    amounts: Vec<i32>,
    index: HashMap<Arc<str>, usize>,
}

/// `Inventory.isUsableForCrafting`: not damaged, enchanted or renamed.
pub fn usable_for_crafting(stack: &ItemStack) -> bool {
    stack.damage == 0 && stack.enchantments().is_empty() && stack.custom_name().is_none()
}

impl Stacked {
    /// `StackedContents.account`.
    pub fn account(&mut self, item: &Arc<str>, count: i32) {
        match self.index.get(item) {
            Some(&i) => self.amounts[i] += count,
            None => {
                self.index.insert(item.clone(), self.keys.len());
                self.keys.push(item.clone());
                self.amounts.push(count);
            }
        }
    }
    /// `StackedItemContents.accountStack(stack, maxCount)`.
    pub fn account_stack(&mut self, stack: &ItemStack, max: u32) {
        if stack.count > 0 {
            self.account(&stack.item, stack.count.min(max) as i32);
        }
    }
    /// `accountSimpleStack`.
    pub fn account_simple(&mut self, stack: &ItemStack, max: u32) {
        if usable_for_crafting(stack) {
            self.account_stack(stack, max);
        }
    }
    /// Reorders the keys: the given items first, in that order (vanilla's
    /// order for the same items), then the rest as they were.
    pub fn set_order<S: AsRef<str>>(&mut self, order: &[S]) {
        let mut keys: Vec<Arc<str>> = order
            .iter()
            .filter_map(|o| self.index.get_key_value(o.as_ref()).map(|(k, _)| k.clone()))
            .collect();
        for k in &self.keys {
            if !keys.contains(k) {
                keys.push(k.clone());
            }
        }
        let amounts = keys.iter().map(|k| self.amounts[self.index[k]]).collect();
        self.index = keys
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, k)| (k, i))
            .collect();
        self.keys = keys;
        self.amounts = amounts;
    }
    pub fn keys(&self) -> &[Arc<str>] {
        &self.keys
    }
    /// `canCraft(ingredients, null)` without touching the counts (the recipe
    /// book's craftable test; the answer does not depend on the order; no
    /// ingredients at all can always be found).
    pub fn can_craft(&self, ingredients: &[&Ingredient]) -> bool {
        self.clone().try_pick(ingredients, 1, None)
    }
    /// `getResultUpperBound`.
    fn upper_bound(&self, ingredients: &[&Ingredient]) -> i32 {
        let mut min = i32::MAX;
        'ingredients: for ing in ingredients {
            let mut max = 0;
            for (key, &count) in self.keys.iter().zip(&self.amounts) {
                if count > max {
                    if ing.items.contains(&**key) {
                        max = count;
                    }
                    if max >= min {
                        continue 'ingredients;
                    }
                }
            }
            min = max;
            if min == 0 {
                break;
            }
        }
        min
    }
    /// `tryPick` (`canCraft(recipe, amount, output)`).
    pub fn try_pick(
        &mut self,
        ingredients: &[&Ingredient],
        amount: i32,
        output: Option<&mut Vec<Arc<str>>>,
    ) -> bool {
        Picker::new(self, ingredients).try_pick(amount, output)
    }
    /// `tryPickAll` (`getBiggestCraftableStack`).
    pub fn try_pick_all(
        &mut self,
        ingredients: &[&Ingredient],
        max_size: i32,
        output: Option<&mut Vec<Arc<str>>>,
    ) -> i32 {
        Picker::new(self, ingredients).try_pick_all(max_size, output)
    }
}

/// `StackedContents.RecipePicker`: augmenting paths over item-ingredient pairs.
struct Picker<'a> {
    stacked: &'a mut Stacked,
    ingredients: Vec<&'a Ingredient>,
    /// Indices into the stacked keys of the items any ingredient accepts.
    items: Vec<usize>,
    connection: Vec<bool>,
    assigned: Vec<bool>,
    satisfied: Vec<bool>,
    visited_ingredient: Vec<bool>,
    visited_item: Vec<bool>,
    path: Vec<usize>,
}

impl<'a> Picker<'a> {
    fn new(stacked: &'a mut Stacked, ingredients: &[&'a Ingredient]) -> Self {
        // getUniqueAvailableIngredientItems
        let items: Vec<usize> = (0..stacked.keys.len())
            .filter(|&i| {
                stacked.amounts[i] > 0
                    && ingredients
                        .iter()
                        .any(|g| g.items.contains(&*stacked.keys[i]))
            })
            .collect();
        let (ni, nt) = (ingredients.len(), items.len());
        let mut connection = vec![false; ni * nt];
        for (g, ing) in ingredients.iter().enumerate() {
            for (t, &key) in items.iter().enumerate() {
                if ing.items.contains(&*stacked.keys[key]) {
                    connection[t * ni + g] = true;
                }
            }
        }
        Self {
            stacked,
            ingredients: ingredients.to_vec(),
            items,
            connection,
            assigned: vec![false; ni * nt],
            satisfied: vec![false; ni],
            visited_ingredient: vec![false; ni],
            visited_item: vec![false; nt],
            path: Vec::new(),
        }
    }
    fn at(&self, item: usize, ingredient: usize) -> usize {
        item * self.ingredients.len() + ingredient
    }
    fn clear_visited(&mut self) {
        self.visited_ingredient.fill(false);
        self.visited_item.fill(false);
    }
    fn try_pick(&mut self, capacity: i32, mut output: Option<&mut Vec<Arc<str>>>) -> bool {
        if capacity <= 0 {
            return true;
        }
        let mut satisfied_count = 0;
        loop {
            let Some(path) = self.try_assigning_new_item(capacity) else {
                let valid = satisfied_count == self.ingredients.len();
                let has_output = valid && output.is_some();
                self.clear_visited();
                self.satisfied.fill(false);
                for g in 0..self.ingredients.len() {
                    for t in 0..self.items.len() {
                        let at = self.at(t, g);
                        if self.assigned[at] {
                            self.assigned[at] = false;
                            let key = self.items[t];
                            self.stacked.amounts[key] += capacity;
                            if has_output && let Some(out) = output.as_deref_mut() {
                                out.push(self.stacked.keys[key].clone());
                            }
                            break;
                        }
                    }
                }
                return valid;
            };
            let key = self.items[path[0]];
            self.stacked.amounts[key] -= capacity;
            self.satisfied[path[path.len() - 1]] = true;
            satisfied_count += 1;
            for i in 0..path.len() - 1 {
                if i & 1 == 0 {
                    let at = self.at(path[i], path[i + 1]);
                    self.assigned[at] = true;
                } else {
                    let at = self.at(path[i + 1], path[i]);
                    self.assigned[at] = false;
                }
            }
        }
    }
    fn try_assigning_new_item(&mut self, capacity: i32) -> Option<Vec<usize>> {
        self.clear_visited();
        for t in 0..self.items.len() {
            if self.stacked.amounts[self.items[t]] >= capacity
                && let Some(path) = self.find_path(t)
            {
                return Some(path);
            }
        }
        None
    }
    fn find_path(&mut self, start: usize) -> Option<Vec<usize>> {
        self.path.clear();
        self.visited_item[start] = true;
        self.path.push(start);
        while !self.path.is_empty() {
            let len = self.path.len();
            if (len - 1) & 1 == 0 {
                let item = self.path[len - 1];
                for g in 0..self.ingredients.len() {
                    let at = self.at(item, g);
                    if !self.visited_ingredient[g] && self.connection[at] && !self.assigned[at] {
                        self.visited_ingredient[g] = true;
                        self.path.push(g);
                        break;
                    }
                }
            } else {
                let ingredient = self.path[len - 1];
                if !self.satisfied[ingredient] {
                    return Some(self.path.clone());
                }
                for t in 0..self.items.len() {
                    if !self.visited_item[t] && self.assigned[self.at(t, ingredient)] {
                        self.visited_item[t] = true;
                        self.path.push(t);
                        break;
                    }
                }
            }
            if self.path.len() == len {
                self.path.pop();
            }
        }
        None
    }
    fn try_pick_all(&mut self, max_size: i32, output: Option<&mut Vec<Arc<str>>>) -> i32 {
        let mut min = 0i32;
        // Java int arithmetic: an empty ingredient list overflows as vanilla does.
        let mut max = max_size
            .min(self.stacked.upper_bound(&self.ingredients))
            .wrapping_add(1);
        loop {
            let mid = min.wrapping_add(max) / 2;
            if self.try_pick(mid, None) {
                if max.wrapping_sub(min) <= 1 {
                    if mid > 0 {
                        self.try_pick(mid, output);
                    }
                    return mid;
                }
                min = mid;
            } else {
                max = mid;
            }
        }
    }
}

/// `RecipeBookMenu.PostPlaceAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostPlace {
    Nothing,
    /// The client shows the recipe as a ghost (`ClientboundPlaceGhostRecipePacket`).
    Ghost,
}

/// Why a viewer transfer could not move a complete set of ingredients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferError {
    Missing,
    NoRoom,
    Unavailable,
}

/// The menu slots a placement works on.
struct Grid {
    width: usize,
    height: usize,
    /// `inputGridSlots` and `slotsToClear` as menu slot indices.
    inputs: Vec<usize>,
    clear: Vec<usize>,
    /// The slots `testClearGrid`, `handleRecipeClicked`'s early return and
    /// `getStackSize` loop over: `0..width * height + 1`, skipping the
    /// result slot. The same as `inputs` except for a furnace, whose fuel
    /// slot counts there (1.21.2 passes only the input slot, but 1.21.1's
    /// loops run over the menu slots, so the fuel slot is checked too).
    checked: Vec<usize>,
}

impl Menu {
    fn place_grid(&self) -> Option<Grid> {
        match self.kind {
            Kind::Inventory => Some(Grid {
                width: 2,
                height: 2,
                inputs: (1..5).collect(),
                clear: (1..5).collect(),
                checked: (1..5).collect(),
            }),
            Kind::Crafting => Some(Grid {
                width: 3,
                height: 3,
                inputs: (1..10).collect(),
                clear: (1..10).collect(),
                checked: (1..10).collect(),
            }),
            Kind::Furnace(_) => Some(Grid {
                width: 1,
                height: 1,
                inputs: vec![0],
                clear: vec![0, 2],
                checked: vec![0, 1],
            }),
            // A mod menu type's crafting grid places as a crafting table's.
            Kind::Mod(t) => t.crafting.map(|c| Grid {
                width: c.size,
                height: c.size,
                inputs: c.grid_slots().collect(),
                clear: c.grid_slots().collect(),
                checked: c.grid_slots().collect(),
            }),
            _ => None,
        }
    }

    /// `Inventory.fillStackedContents` then the menu's
    /// `fillCraftSlotsStackedContents`.
    pub fn stacked_contents(&self, env: &Env) -> Stacked {
        let mut stacked = Stacked::default();
        for stack in self.containers[PLAYER][..36].iter().flatten() {
            stacked.account_simple(stack, Self::max_stack(env, stack));
        }
        // The mods' extra sources, after the inventory.
        for stack in self.sources.iter().flatten().flatten() {
            stacked.account_simple(stack, Self::max_stack(env, stack));
        }
        match self.kind {
            // A furnace's SimpleContainer counts all three slots, unfiltered.
            Kind::Furnace(_) => {
                for stack in self.containers[MAIN].iter().flatten() {
                    stacked.account_stack(stack, Self::max_stack(env, stack));
                }
            }
            _ => {
                for stack in self.containers[GRID].iter().flatten() {
                    stacked.account_simple(stack, Self::max_stack(env, stack));
                }
            }
        }
        // 1.21.1's picker tries the available items in ascending stacking-id
        // order; the registry order is the stacking-id order. A harness
        // order given to `place_recipe` still wins (it reorders below).
        stacked.set_order(&env.items.registry_order);
        stacked
    }

    /// `RecipeBookMenu.handlePlacement` for the recipe `id`
    /// (`ServerPlaceRecipe.placeRecipe`). `allow_drop` is the player being in
    /// creative; `order` the iteration order of the counted items, if known.
    pub fn place_recipe(
        &mut self,
        env: &Env,
        id: &str,
        use_max: bool,
        allow_drop: bool,
        order: Option<&[String]>,
    ) -> PostPlace {
        let Some(grid) = self.place_grid() else {
            return PostPlace::Nothing;
        };
        let Some(placement) = env.recipes.placement(id) else {
            return PostPlace::Nothing;
        };
        if placement.impossible() {
            return PostPlace::Nothing;
        }
        if !allow_drop && !self.test_clear_grid(env, &grid) {
            return PostPlace::Nothing;
        }
        let mut stacked = self.stacked_contents(env);
        if let Some(order) = order {
            stacked.set_order(order);
        }
        let ingredients: Vec<&Ingredient> = placement.ingredients.iter().collect();
        let post = if stacked.try_pick(&ingredients, 1, None) {
            let matches = self.recipe_in_grid(env, id);
            self.place(env, &grid, &placement, &mut stacked, use_max, matches);
            PostPlace::Nothing
        } else {
            self.clear_grid(env, &grid);
            PostPlace::Ghost
        };
        // `RecipeBookMenu.handlePlacement` ends with `finishPlacingRecipe`:
        // `CraftingMenu`'s recomputes the result from the grid (the
        // inventory menu's `slotsChanged` already did so per slot); the
        // other menus have the base no-op. There is no
        // `AbstractCraftingMenu` in 1.21.1.
        self.recompute(env);
        post
    }

    /// Move one set of ingredients from the player's real inventory and grid,
    /// or with `all` as many as they allow (`useMaxItems`: the largest count
    /// every grid slot can take, alternatives shared out by
    /// `StackedItemContents`, capped at the ingredients' stack size).
    /// The viewer leaves both alone on failure, including in creative mode.
    pub fn transfer_recipe(&mut self, env: &Env, id: &str, all: bool) -> Result<(), TransferError> {
        if !(matches!(self.kind, Kind::Inventory | Kind::Crafting) || self.mod_crafting().is_some())
            || self.carried.is_some()
        {
            return Err(TransferError::Unavailable);
        }
        let grid = self.place_grid().ok_or(TransferError::Unavailable)?;
        let placement = env
            .recipes
            .placement(id)
            .ok_or(TransferError::Unavailable)?;
        if placement.impossible()
            || placement.ingredients.len() > grid.inputs.len()
            || placement
                .shaped
                .is_some_and(|(w, h)| w > grid.width || h > grid.height)
        {
            return Err(TransferError::Unavailable);
        }
        let mut stacked = self.stacked_contents(env);
        let ingredients: Vec<_> = placement.ingredients.iter().collect();
        if !stacked.try_pick(&ingredients, 1, None) {
            return Err(TransferError::Missing);
        }
        // The vanilla placement can return leftover grid items as drops.
        // A viewer transfer must keep the original slots if it cannot move
        // every input without dropping anything.
        let previous = self.containers.clone();
        let sources = self.sources.clone();
        let (drops, dropped) = (self.drops.len(), self.dropped.len());
        self.place(env, &grid, &placement, &mut stacked, all, false);
        let no_room = self.dropped.len() != dropped;
        if no_room || !self.recipe_in_grid(env, id) {
            self.containers = previous;
            self.sources = sources;
            self.drops.truncate(drops);
            self.dropped.truncate(dropped);
            return Err(if no_room {
                TransferError::NoRoom
            } else {
                TransferError::Unavailable
            });
        }
        self.recompute(env);
        Ok(())
    }

    /// `recipeMatches`: the recipe already fills the grid.
    fn recipe_in_grid(&self, env: &Env, id: &str) -> bool {
        match self.kind {
            Kind::Furnace(_) => {
                let name = id.trim_start_matches("minecraft:");
                match (
                    env.recipes.cooking.iter().find(|c| c.id == name),
                    self.containers[MAIN][0].as_ref(),
                ) {
                    (Some(c), Some(input)) => c.ingredient.test(input),
                    _ => false,
                }
            }
            _ => env
                .recipes
                .recipe_matches(id, &self.containers[GRID], self.grid_size),
        }
    }

    fn place(
        &mut self,
        env: &Env,
        grid: &Grid,
        placement: &Placement,
        stacked: &mut Stacked,
        use_max: bool,
        matches: bool,
    ) {
        let ingredients: Vec<&Ingredient> = placement.ingredients.iter().collect();
        let biggest = stacked.try_pick_all(&ingredients, i32::MAX, None);
        if matches {
            for &s in &grid.checked {
                if let Some(stack) = self.slot(s)
                    && (biggest.min(Self::max_stack(env, stack) as i32) as i64)
                        < i64::from(stack.count) + 1
                {
                    return;
                }
            }
        }
        // calculateAmountToCraft
        let amount = if use_max {
            biggest
        } else if matches {
            let smallest = grid
                .checked
                .iter()
                .filter_map(|&s| self.slot(s))
                .map(|s| s.count as i32)
                .min();
            smallest.map_or(i32::MAX, |n| n + 1)
        } else {
            1
        };
        let mut used = Vec::new();
        if !stacked.try_pick(&ingredients, amount, Some(&mut used)) {
            return;
        }
        // clampToMaxStackSize
        let adjusted = used.iter().fold(amount, |n, item| {
            n.min(env.items.get(item).map_or(1, |i| i.max_stack) as i32)
        });
        if adjusted != amount {
            used.clear();
            if !stacked.try_pick(&ingredients, adjusted, Some(&mut used)) {
                return;
            }
        }
        self.clear_grid(env, grid);
        let (w, h) = placement.shaped.unwrap_or((grid.width, grid.height));
        let slots: Vec<i32> = placement.slots.clone();
        for (ingredient, index) in
            crate::recipe_book::place_cells(grid.width, grid.height, w, h, &slots)
        {
            if ingredient == -1 {
                continue;
            }
            let target = grid.inputs[index];
            let item = used[ingredient as usize].clone();
            let mut remaining = adjusted;
            while remaining > 0 {
                remaining = self.move_item_to_grid(target, &item, remaining);
                if remaining == -1 {
                    break;
                }
            }
        }
    }

    /// `moveItemToGrid`: the rest still to move, or -1 when nothing matches.
    /// The inventory first, then the mods' extra sources in order.
    /// `findSlotMatchingUnusedItem` takes only a stack with the item's own
    /// components (`isSameItemSameComponents` against the plain stack
    /// `fromStackingIndex` builds): a counted stack carrying any other
    /// component — lore, custom data — is not moved, even though it was
    /// counted. 1.21.2's `findSlotMatchingCraftingIngredient` matches by
    /// item holder only, so this check is 1.21.1's.
    fn move_item_to_grid(&mut self, target: usize, item: &str, count: i32) -> i32 {
        let existing = self.slot(target).cloned();
        let sought = ItemStack::new(item, 1);
        let fits = |s: &Option<ItemStack>| {
            s.as_ref().is_some_and(|s| {
                &*s.item == item
                    && usable_for_crafting(s)
                    && s.same_item_same_components(&sought)
                    && existing
                        .as_ref()
                        .is_none_or(|e| e.same_item_same_components(s))
            })
        };
        let found = match (0..36).find(|&i| fits(&self.containers[PLAYER][i])) {
            Some(i) => Some((None, i)),
            None => self
                .sources
                .iter()
                .enumerate()
                .find_map(|(k, source)| source.iter().position(fits).map(|i| (Some(k), i))),
        };
        let Some((source, i)) = found else {
            return -1;
        };
        let cell = match source {
            None => &mut self.containers[PLAYER][i],
            Some(k) => &mut self.sources[k][i],
        };
        let taken = match cell.as_mut() {
            Some(have) if (count as u32) < have.count => split(have, count as u32),
            _ => cell.take().expect("found"),
        };
        tidy(cell);
        let taken_count = taken.count as i32;
        let slot = self.slots[target];
        match self.containers[slot.container][slot.index].as_mut() {
            None => self.containers[slot.container][slot.index] = Some(taken),
            Some(have) => have.count += taken.count,
        }
        count - taken_count
    }

    /// `clearGrid`: the slots to clear go back to the inventory (or drop),
    /// then the grid empties (`clearCraftingContent`).
    fn clear_grid(&mut self, env: &Env, grid: &Grid) {
        for &s in &grid.clear {
            let slot = self.slots[s];
            if let Some(stack) = self.containers[slot.container][slot.index].clone() {
                let mut copy = stack;
                self.place_back(env, &mut copy);
            }
        }
        match self.kind {
            Kind::Furnace(_) => {
                for &s in &grid.clear {
                    let slot = self.slots[s];
                    self.containers[slot.container][slot.index] = None;
                }
            }
            _ => {
                self.containers[GRID].fill(None);
                self.containers[RESULT][0] = None;
            }
        }
    }

    /// `Inventory.placeItemBackInInventory`.
    pub(super) fn place_back(&mut self, env: &Env, stack: &mut ItemStack) {
        while stack.count > 0 {
            let slot = self
                .slot_with_space(env, stack)
                .or_else(|| (0..36).find(|&i| self.containers[PLAYER][i].is_none()));
            let Some(slot) = slot else {
                let dropped = std::mem::replace(
                    stack,
                    ItemStack {
                        count: 0,
                        ..stack.clone()
                    },
                );
                self.drop_stack(&dropped);
                break;
            };
            let have = self.containers[PLAYER][slot]
                .as_ref()
                .map_or(0, |s| s.count);
            let space = Self::max_stack(env, stack).saturating_sub(have);
            let mut part = split(stack, space);
            self.inventory_add_at(env, slot, &mut part);
        }
    }

    /// `Inventory.add(slot, stack)`.
    fn inventory_add_at(&mut self, env: &Env, slot: usize, stack: &mut ItemStack) {
        if stack.count == 0 {
            return;
        }
        if Self::damageable(env, stack) && stack.damage > 0 {
            self.containers[PLAYER][slot] = Some(stack.clone());
            stack.count = 0;
            return;
        }
        loop {
            let last = stack.count;
            // addResource(slot, stack)
            let cell = self.containers[PLAYER][slot].get_or_insert_with(|| ItemStack {
                count: 0,
                ..stack.clone()
            });
            let room = Self::max_stack(env, cell).saturating_sub(cell.count);
            let add = stack.count.min(room);
            cell.count += add;
            stack.count -= add;
            tidy(&mut self.containers[PLAYER][slot]);
            if stack.count == 0 || stack.count >= last {
                if stack.count == last && self.creative {
                    stack.count = 0;
                }
                return;
            }
        }
    }

    /// `testClearGrid`: whether the inventory can take the grid back.
    fn test_clear_grid(&self, env: &Env, grid: &Grid) -> bool {
        let mut free_slots: Vec<ItemStack> = Vec::new();
        let free_in_inventory = self.containers[PLAYER][..36]
            .iter()
            .filter(|s| s.is_none())
            .count();
        for &s in &grid.checked {
            let Some(mut stack) = self.slot(s).cloned() else {
                continue;
            };
            let with_space = self.slot_with_space(env, &stack);
            if with_space.is_none() && free_slots.len() <= free_in_inventory {
                for listed in &mut free_slots {
                    let max = Self::max_stack(env, listed);
                    if listed.item == stack.item
                        && listed.count != max
                        && listed.count + stack.count <= max
                    {
                        listed.count += stack.count;
                        stack.count = 0;
                        break;
                    }
                }
                if stack.count > 0 {
                    if free_slots.len() >= free_in_inventory {
                        return false;
                    }
                    free_slots.push(stack);
                }
            } else if with_space.is_none() {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod transfer_all_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn ing(items: &[&str]) -> Ingredient {
        Ingredient::of(items.iter().map(|s| (*s).to_owned()).collect())
    }
    fn have(items: &[(&str, i32)]) -> Stacked {
        let mut s = Stacked::default();
        for (item, n) in items {
            s.account(&Arc::from(*item), *n);
        }
        s
    }
    #[test]
    fn a_single_item_can_fill_several_ingredients() {
        let planks = ing(&["minecraft:oak_planks", "minecraft:birch_planks"]);
        let reqs = [&planks, &planks, &planks, &planks];
        let mut a = have(&[("minecraft:oak_planks", 2), ("minecraft:birch_planks", 2)]);
        assert!(a.can_craft(&reqs));
        // Two sets need 8 planks, but only 4 are there.
        assert!(!a.try_pick(&reqs, 2, None));
        assert_eq!(a.try_pick_all(&reqs, i32::MAX, None), 1);
        assert_eq!(
            have(&[("minecraft:oak_planks", 64)]).try_pick_all(&reqs, i32::MAX, None),
            16
        );
        // Picking leaves the counts as they were.
        assert!(a.try_pick(&reqs, 1, None));
        assert!(a.can_craft(&reqs));
    }
    #[test]
    fn the_matching_reassigns_flexible_ingredients() {
        // The first ingredient takes either item, the second only the stick:
        // the first item tried (the stick) moves over to free it.
        let any = ing(&["minecraft:stick", "minecraft:bone"]);
        let stick = ing(&["minecraft:stick"]);
        let mut a = have(&[("minecraft:stick", 1), ("minecraft:bone", 1)]);
        let mut used = Vec::new();
        assert!(a.try_pick(&[&any, &stick], 1, Some(&mut used)));
        assert_eq!(&*used[0], "minecraft:bone");
        assert_eq!(&*used[1], "minecraft:stick");
        assert!(!have(&[("minecraft:stick", 1)]).can_craft(&[&any, &stick]));
    }
    #[test]
    fn the_order_decides_between_fitting_items() {
        let planks = ing(&["minecraft:oak_planks", "minecraft:birch_planks"]);
        let mut a = have(&[("minecraft:oak_planks", 4), ("minecraft:birch_planks", 4)]);
        let mut used = Vec::new();
        a.try_pick(&[&planks], 1, Some(&mut used));
        assert_eq!(&*used[0], "minecraft:oak_planks");
        a.set_order(&["minecraft:birch_planks".to_owned()]);
        used.clear();
        a.try_pick(&[&planks], 1, Some(&mut used));
        assert_eq!(&*used[0], "minecraft:birch_planks");
    }
    #[test]
    fn damaged_or_named_stacks_are_not_counted() {
        let mut named = ItemStack::new("minecraft:stick", 4);
        named.data_mut().custom_name = Some(horizon_world::nbt::Tag::String("x".into()));
        let mut damaged = ItemStack::new("minecraft:iron_sword", 1);
        damaged.damage = 3;
        let mut s = Stacked::default();
        for stack in [&named, &damaged, &ItemStack::new("minecraft:stick", 2)] {
            s.account_simple(stack, 64);
        }
        assert_eq!(s.keys().len(), 1);
        assert!(s.can_craft(&[&ing(&["minecraft:stick"]), &ing(&["minecraft:stick"])]));
        assert!(!s.can_craft(&[&ing(&["minecraft:stick"]); 3]));
    }

    /// A menu's `Env` over test tables: no data files, so the recipes and
    /// the registry order are set by the test.
    struct Fixture {
        items: crate::items::Items,
        recipes: crate::crafting::Recipes,
        brewing: crate::brewing::Brewing,
        banners: crate::banner::Banners,
        station_recipes: crate::stations::StationRecipes,
        enchantments: crate::enchant::Enchantments,
        names: crate::creative::Names,
    }

    impl Fixture {
        fn new(items: crate::items::Items, recipes: crate::crafting::Recipes) -> Self {
            let root = std::path::Path::new("");
            Self {
                brewing: crate::brewing::Brewing::load(
                    root,
                    &items,
                    &horizon_world::loot::PackOverlay::NONE,
                ),
                banners: crate::banner::Banners::load(root),
                station_recipes: crate::stations::StationRecipes::default(),
                enchantments: crate::enchant::Enchantments::default(),
                names: crate::creative::Names::default(),
                items,
                recipes,
            }
        }
        fn env(&self) -> Env<'_> {
            Env {
                items: &self.items,
                recipes: &self.recipes,
                brewing: &self.brewing,
                banners: &self.banners,
                station_recipes: &self.station_recipes,
                enchantments: &self.enchantments,
                names: &self.names,
                trade: None,
                maps: None,
                limited_crafting: false,
                known_recipes: None,
            }
        }
    }

    /// Items with real defaults for the smelting tests: `place` clamps the
    /// amount to the item's registered max stack, and `Items::for_tests`
    /// knows no items, which clamps every amount to one. The defaults come
    /// from the real loader over a three-item `items.json` (empty components,
    /// so every default applies); the directory is removed right after.
    fn smelting_items() -> crate::items::Items {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "item48-smelting-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("items.json"),
            r#"{"minecraft:iron_ore": {}, "minecraft:coal": {}, "minecraft:iron_ingot": {}}"#,
        )
        .unwrap();
        let items = crate::items::Items::catalog(&dir, &horizon_world::loot::PackOverlay::NONE)
            .expect("smelting items load");
        std::fs::remove_dir_all(&dir).unwrap();
        items
    }

    fn smelting_fixture() -> Fixture {
        let mut recipes = crate::crafting::Recipes::empty();
        recipes.cooking.push(crate::crafting::Cooking {
            id: "iron_ingot".to_owned(),
            category: "misc".to_owned(),
            group: String::new(),
            kind: "minecraft:smelting".to_owned(),
            ingredient: ing(&["minecraft:iron_ore"]),
            result: ItemStack::new("minecraft:iron_ingot", 1),
            experience: 0.7,
            time: 200,
        });
        Fixture::new(smelting_items(), recipes)
    }

    fn stack(item: &str, count: u32) -> Option<ItemStack> {
        Some(ItemStack::new(&format!("minecraft:{item}"), count))
    }

    #[test]
    fn the_picker_tries_items_in_registry_order() {
        // 1.21.1's `RecipePicker` collects the available items in an
        // `IntAVLTreeSet`: ascending stacking-id order, whatever order
        // they were counted in. Oak has the lower registry id here.
        let planks = ing(&["minecraft:oak_planks", "minecraft:birch_planks"]);
        let mut a = have(&[("minecraft:birch_planks", 4), ("minecraft:oak_planks", 4)]);
        a.set_order(&[
            Arc::from("minecraft:oak_planks"),
            Arc::from("minecraft:birch_planks"),
        ]);
        let mut used = Vec::new();
        assert!(a.try_pick(&[&planks], 1, Some(&mut used)));
        assert_eq!(&*used[0], "minecraft:oak_planks");
    }

    #[test]
    fn stacked_contents_start_in_registry_order() {
        // The counted items start in stacking-id order even when the
        // inventory holds them the other way round, so a placement picks
        // the same item vanilla's picker would.
        let mut items = crate::items::Items::for_tests(Default::default());
        items.registry_order = vec![
            Arc::from("minecraft:oak_planks"),
            Arc::from("minecraft:birch_planks"),
        ];
        let fix = Fixture::new(items, crate::crafting::Recipes::empty());
        let env = fix.env();
        let mut menu = Menu::new(Kind::Inventory);
        menu.set_player_item(0, stack("birch_planks", 4));
        menu.set_player_item(1, stack("oak_planks", 4));
        let stacked = menu.stacked_contents(&env);
        assert_eq!(
            stacked.keys(),
            [
                Arc::from("minecraft:oak_planks"),
                Arc::from("minecraft:birch_planks")
            ]
        );
    }

    #[test]
    fn a_stack_with_other_components_is_counted_but_not_moved() {
        // `findSlotMatchingUnusedItem` needs the stack's components to
        // match the plain stack `fromStackingIndex` builds: a stack
        // carrying custom data is counted for `canCraft` but never moved
        // into the grid.
        let fix = Fixture::new(
            crate::items::Items::for_tests(Default::default()),
            crate::crafting::Recipes::empty(),
        );
        let env = fix.env();
        let mut menu = Menu::new(Kind::Inventory);
        let mut marked = ItemStack::new("minecraft:oak_planks", 4);
        marked.data_mut().set_other(
            "minecraft:custom_data",
            Some(horizon_world::nbt::Tag::compound(vec![(
                "x",
                horizon_world::nbt::Tag::Int(1),
            )])),
        );
        menu.set_player_item(0, Some(marked));
        menu.set_player_item(1, stack("oak_planks", 4));
        // The marked stack is counted: four of each is eight planks.
        assert_eq!(
            menu.stacked_contents(&env).try_pick_all(
                &[&ing(&["minecraft:oak_planks"])],
                i32::MAX,
                None
            ),
            8
        );
        assert_eq!(menu.move_item_to_grid(1, "minecraft:oak_planks", 2), 0);
        assert_eq!(menu.slot(1).map(|s| s.count), Some(2));
        assert_eq!(
            menu.containers[PLAYER][0].as_ref().map(|s| s.count),
            Some(4)
        );
        assert_eq!(
            menu.containers[PLAYER][1].as_ref().map(|s| s.count),
            Some(2)
        );
        // With only the marked stack left, nothing moves at all.
        menu.set_player_item(1, None);
        menu.set_slot(&env, 1, None);
        assert_eq!(menu.move_item_to_grid(1, "minecraft:oak_planks", 1), -1);
        assert!(menu.slot(1).is_none());
    }

    #[test]
    fn a_furnace_placement_counts_the_fuel_slot_for_the_amount() {
        // `getStackSize` loops over `0..width * height + 1` skipping the
        // result slot: for a furnace that is the input and the fuel slot,
        // so two coal caps the amount at three even with five ore in.
        let fix = smelting_fixture();
        let env = fix.env();
        let mut menu = Menu::new(Kind::Furnace("smelting"));
        menu.set_player_item(0, stack("iron_ore", 5));
        menu.set_slot(&env, 0, stack("iron_ore", 5));
        menu.set_slot(&env, 1, stack("coal", 2));
        assert_eq!(
            menu.place_recipe(&env, "minecraft:iron_ingot", false, false, None),
            PostPlace::Nothing
        );
        assert_eq!(menu.slot(0).map(|s| s.count), Some(3));
        assert_eq!(menu.slot(1).map(|s| s.count), Some(2));
        assert_eq!(
            menu.containers[PLAYER][0].as_ref().map(|s| s.count),
            Some(7)
        );
    }

    #[test]
    fn a_full_fuel_slot_refuses_a_matching_furnace_placement() {
        // `handleRecipeClicked` returns early when any checked slot holds
        // more than the biggest craftable stack can add to: a full stack
        // of coal blocks placing more ore into a matching furnace.
        let fix = smelting_fixture();
        let env = fix.env();
        let mut menu = Menu::new(Kind::Furnace("smelting"));
        menu.set_player_item(0, stack("iron_ore", 5));
        menu.set_slot(&env, 0, stack("iron_ore", 5));
        menu.set_slot(&env, 1, stack("coal", 64));
        assert_eq!(
            menu.place_recipe(&env, "minecraft:iron_ingot", false, false, None),
            PostPlace::Nothing
        );
        assert_eq!(menu.slot(0).map(|s| s.count), Some(5));
        assert_eq!(menu.slot(1).map(|s| s.count), Some(64));
        assert_eq!(
            menu.containers[PLAYER][0].as_ref().map(|s| s.count),
            Some(5)
        );
    }

    #[test]
    fn a_furnace_placement_is_refused_when_the_fuel_cannot_go_back() {
        // `testClearGrid` checks the fuel slot too: with a full inventory
        // the coal has nowhere to go, so the placement is refused even
        // though the ore itself would fit back.
        let fix = smelting_fixture();
        let env = fix.env();
        let mut menu = Menu::new(Kind::Furnace("smelting"));
        menu.set_player_item(0, stack("iron_ore", 60));
        for i in 1..36 {
            menu.set_player_item(i, stack("stone", 64));
        }
        menu.set_slot(&env, 0, stack("iron_ore", 5));
        menu.set_slot(&env, 1, stack("coal", 2));
        assert_eq!(
            menu.place_recipe(&env, "minecraft:iron_ingot", false, false, None),
            PostPlace::Nothing
        );
        assert_eq!(menu.slot(0).map(|s| s.count), Some(5));
        assert_eq!(menu.slot(1).map(|s| s.count), Some(2));
        assert_eq!(
            menu.containers[PLAYER][0].as_ref().map(|s| s.count),
            Some(60)
        );
    }
}
