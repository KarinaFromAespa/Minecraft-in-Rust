//! `BundleContents.Mutable`: what a bundle takes in and gives back, by
//! weight. The menus (`menu`, `lan::menu`) run `BundleItem`'s click
//! overrides on it.
use crate::item_data::BundleSelected;
use crate::items::{ItemStack, Items};
use horizon_world::nbt::Tag;

/// A bundle weight: vanilla's `Fraction`, exact and kept reduced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Weight {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}

impl Weight {
    const ZERO: Self = Self { n: 0, d: 1 };
    const ONE: Self = Self { n: 1, d: 1 };

    fn new(n: i128, d: i128) -> Self {
        let g = gcd(n, d);
        Self { n: n / g, d: d / g }
    }

    fn add(self, o: Self) -> Self {
        Self::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }

    fn sub(self, o: Self) -> Self {
        self.add(Self { n: -o.n, d: o.d })
    }

    fn times(self, count: u32) -> Self {
        Self::new(self.n * i128::from(count), self.d)
    }

    /// `this.divideBy(item).intValue()` (truncated), at least 0.
    fn how_many(self, item: Self) -> u32 {
        let q = (self.n * item.d) / (self.d * item.n);
        u32::try_from(q.max(0)).unwrap_or(u32::MAX)
    }
}

/// The sounds of `BundleItem` (`Entity.playSound` at the player): insert
/// and remove one at volume 0.8 and pitch `0.8 + random * 0.4`, a failed
/// insert at 1, 1; the drop of its contents is played at the player's block
/// like remove one.
pub const INSERT: &str = "minecraft:item.bundle.insert";
pub const INSERT_FAIL: &str = "minecraft:item.bundle.insert_fail";
pub const REMOVE_ONE: &str = "minecraft:item.bundle.remove_one";
pub const DROP_CONTENTS: &str = "minecraft:item.bundle.drop_contents";

fn max_stack(items: &Items, stack: &ItemStack) -> u32 {
    items.get(&stack.item).map_or(64, |i| i.max_stack).max(1)
}

/// The stack's `bundle_contents`, when it has the component.
fn contents_of<'a>(items: &Items, stack: &'a ItemStack) -> Option<&'a [ItemStack]> {
    let inside = stack.data().map_or(&[][..], |d| &d.bundle_contents[..]);
    let bundle = items.get(&stack.item).is_some_and(|i| i.bundle);
    (bundle || !inside.is_empty()).then_some(inside)
}

/// `BundleContents.getWeight`: a nested bundle weighs its contents plus
/// 1/16, a beehive with bees 1, the rest 1 / max stack size.
fn item_weight(items: &Items, stack: &ItemStack) -> Weight {
    if let Some(inside) = contents_of(items, stack) {
        return contents_weight(items, inside).add(Weight::new(1, 16));
    }
    let bees = stack
        .data()
        .and_then(|d| d.other("minecraft:bees"))
        .is_some_and(|b| matches!(b, Tag::List(l) if !l.is_empty()));
    if bees {
        Weight::ONE
    } else {
        Weight::new(1, i128::from(max_stack(items, stack)))
    }
}

fn contents_weight(items: &Items, inside: &[ItemStack]) -> Weight {
    inside.iter().fold(Weight::ZERO, |w, s| {
        w.add(item_weight(items, s).times(s.count))
    })
}

/// `BundleContents.canItemBeInBundle`: shulker boxes don't fit.
pub fn can_be_in_bundle(stack: &ItemStack) -> bool {
    stack.count > 0 && !stack.item.ends_with("shulker_box")
}

/// `BundleItem.onDestroyed` (`ItemStack.onDestroyed` for a bundle): the stack
/// is emptied and every stack it held comes back as its own item copy, which
/// `ItemUtils.onContainerDestroyed` drops where the entity lay.
pub fn destroyed(stack: &mut ItemStack) -> Vec<ItemStack> {
    let Some(data) = stack.extra.as_deref_mut() else {
        return Vec::new();
    };
    if data.bundle_contents.is_empty() {
        return Vec::new();
    }
    // `set(BUNDLE_CONTENTS, BundleContents.EMPTY)`: no contents and no
    // selected index left.
    let spilled = std::mem::take(&mut data.bundle_contents);
    data.bundle_selected = BundleSelected(-1);
    stack.tidy();
    spilled
}

/// `BundleContents.Mutable`.
pub struct Contents {
    items: Vec<ItemStack>,
    weight: Weight,
    /// `selectedItem`: an index into `items`, -1 for none.
    selected: i32,
}

impl Contents {
    /// A component collection may belong to any item, including an item with
    /// no previous bundle_contents component. Reuse the same weight model.
    pub fn from_items(items: &Items, inside: Vec<ItemStack>) -> Self {
        let weight = contents_weight(items, &inside);
        Self {
            items: inside,
            weight,
            selected: -1,
        }
    }
    /// The bundle's contents; None when the stack is no bundle.
    pub fn of(items: &Items, stack: &ItemStack) -> Option<Self> {
        let inside = contents_of(items, stack)?.to_vec();
        let weight = contents_weight(items, &inside);
        let selected = stack.data().map_or(-1, |d| d.bundle_selected.0);
        Some(Self {
            items: inside,
            weight,
            selected,
        })
    }

    /// `getMaxAmountToAdd` for `stack`'s kind of item.
    pub fn room_for(&self, items: &Items, stack: &ItemStack) -> u32 {
        Weight::ONE
            .sub(self.weight)
            .how_many(item_weight(items, stack))
    }

    /// `tryInsert`: what fits moves to the front, merged with its kind.
    pub fn try_insert(&mut self, items: &Items, stack: &mut ItemStack) -> u32 {
        if !can_be_in_bundle(stack) {
            return 0;
        }
        let weight = item_weight(items, stack);
        let amount = stack
            .count
            .min(Weight::ONE.sub(self.weight).how_many(weight));
        if amount == 0 {
            return 0;
        }
        self.weight = self.weight.add(weight.times(amount));
        // ItemStack.isStackable: a damaged stack is damageable.
        let stackable = max_stack(items, stack) > 1 && stack.damage == 0;
        let same = self
            .items
            .iter()
            .position(|s| stackable && s.same_item_same_components(stack));
        let added = match same {
            Some(i) => {
                let mut merged = self.items.remove(i);
                merged.count += amount;
                stack.count -= amount;
                merged
            }
            None => {
                let mut part = stack.clone();
                part.count = amount;
                stack.count -= amount;
                part
            }
        };
        self.items.insert(0, added);
        amount
    }

    /// `removeOne`: the selected stack, else the first; nothing is selected after.
    pub fn remove_one(&mut self, items: &Items) -> Option<ItemStack> {
        if self.items.is_empty() {
            return None;
        }
        let at =
            usize::try_from(self.selected).map_or(0, |i| if i < self.items.len() { i } else { 0 });
        let stack = self.items.remove(at);
        self.weight = self
            .weight
            .sub(item_weight(items, &stack).times(stack.count));
        self.selected = -1;
        Some(stack)
    }

    /// `getSelectedItemIndex`.
    pub fn selected(&self) -> i32 {
        self.selected
    }

    /// The stacks inside, in display order (the first is the next out).
    pub fn items(&self) -> &[ItemStack] {
        &self.items
    }

    /// `getNumberOfItemsToShow` (1.21.2): a full grid shows 11 and a `+N`, so the last
    /// row keeps its fourth cell for the count. 1.21.1's tooltip shows every
    /// item (its grid grows with the contents), so the tooltip no longer
    /// reads this; the wheel selection in `game/bundles.rs` still does.
    pub fn shown_count(&self) -> usize {
        let count = self.items.len();
        let available: usize = if count > 12 { 11 } else { 12 };
        let on_last_row = count % 4;
        let empty = if on_last_row == 0 { 0 } else { 4 - on_last_row };
        count.min(available.saturating_sub(empty))
    }

    /// `BundleItem.getFullnessDisplay`: the `Fraction` weight as a float.
    /// 1.21.1's tooltip reads only whether the weight fills the bundle
    /// (`is_full`, for the blocked slots); the bar itself is the item's.
    pub fn weight_fraction(&self) -> f32 {
        self.weight.n as f32 / self.weight.d as f32
    }

    /// `Fraction.ONE`: a full bundle's empty tooltip cells draw the blocked
    /// slot.
    pub fn is_full(&self) -> bool {
        self.weight.n >= self.weight.d
    }

    /// `BundleItem.isBarVisible`, `getBarWidth` and `getBarColor`: the fullness bar
    /// (width, RGB). 1.21.1's colour is the constant
    /// `Mth.color(0.4, 0.4, 1.0)` (`0x6666FF`); the blue-until-full-then-red
    /// split is 1.21.2's.
    pub fn bar(&self) -> Option<(i32, u32)> {
        if self.weight.n <= 0 {
            return None;
        }
        let width = (1 + self.weight.n * 12 / self.weight.d).min(13) as i32;
        Some((width, 0x6666FF))
    }

    /// `toImmutable`, written back into the bundle's component.
    pub fn store(self, bundle: &mut ItemStack) {
        let data = bundle.data_mut();
        data.bundle_contents = self.items;
        data.bundle_selected = BundleSelected(self.selected);
        bundle.tidy();
    }
}

/// `BundleItem.toggleSelectedItem`: select `index`, or nothing when it is the
/// selected one already or outside the contents.
pub fn toggle_selected(bundle: &mut ItemStack, index: i32) {
    let Some(data) = bundle.extra.as_deref_mut() else {
        return;
    };
    let inside = (0..data.bundle_contents.len() as i32).contains(&index);
    let selected = if data.bundle_selected.0 != index && inside {
        index
    } else {
        -1
    };
    data.bundle_selected = BundleSelected(selected);
}

#[cfg(test)]
mod tests {
    use super::Weight;

    #[test]
    fn weights_add_up_exactly() {
        let w = Weight::new(1, 64)
            .times(32)
            .add(Weight::new(1, 16).times(4));
        assert_eq!(w, Weight::new(3, 4));
        assert_eq!(Weight::ONE.sub(w).how_many(Weight::new(1, 64)), 16);
        assert_eq!(Weight::ONE.sub(Weight::ONE).how_many(Weight::ONE), 0);
        // An over-full bundle (made by a command) has no room.
        let over = Weight::ONE.sub(Weight::new(5, 4));
        assert_eq!(over.how_many(Weight::new(1, 64)), 0);
    }
}

#[cfg(test)]
mod bar_tests {
    use super::*;
    use std::collections::HashMap;

    fn items() -> Items {
        crate::items::Items::for_tests(HashMap::new())
    }

    #[test]
    fn the_bar_keeps_1_21_1s_constant_blue() {
        let items = items();
        // Empty: no bar at all (`isBarVisible`: weight > 0).
        assert_eq!(Contents::from_items(&items, vec![]).bar(), None);
        // Half full (32 stone of 64): width `1 + 12 * 1/2 = 7`.
        let half = Contents::from_items(&items, vec![ItemStack::new("minecraft:stone", 32)]);
        assert_eq!(half.bar(), Some((7, 0x6666FF)));
        // Full (64 stone): width `min(1 + 12, 13) = 13`, and the colour is
        // still the constant blue — 1.21.1 has no red full bar.
        let full = Contents::from_items(&items, vec![ItemStack::new("minecraft:stone", 64)]);
        assert!(full.is_full());
        assert_eq!(full.bar(), Some((13, 0x6666FF)));
    }
}

// ------------------------------------------------------------- the tooltip

/// `ClientBundleTooltip`'s geometry, relative to the tooltip box's top-left:
/// the background (`container/bundle/background`) over a `gridSizeX` by
/// `gridSizeY` grid of 18 by 20 slots, one cell per item plus the empty cells
/// the grid leaves over, and `MARGIN_Y` below the background.
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipLayout {
    /// The component's own width (`backgroundWidth`) and height
    /// (`backgroundHeight + MARGIN_Y`), the text's excluded.
    pub width: f32,
    pub height: f32,
    /// The background's top-left, the tooltip box's top-left.
    pub origin: [f32; 2],
    /// Every cell of the grid in drawing order (rows top to bottom, columns
    /// left to right): its top-left and the stack in it, or None for a cell
    /// past the contents.
    pub slots: Vec<([f32; 2], Option<ItemStack>)>,
    /// Whether the weight fills the bundle: empty cells draw the blocked slot.
    pub full: bool,
}

/// The tooltip of a bundle's contents (`ClientBundleTooltip`), or None when
/// the stack is not a bundle. `x`/`y` are the box's top-left; 1.21.1 draws
/// the grid left-aligned there (no centring: `getWidth` is the background,
/// not a fixed column), so `box_width` is unused.
pub fn tooltip_layout(
    items: &Items,
    stack: &ItemStack,
    x: f32,
    y: f32,
    _box_width: f32,
) -> Option<TooltipLayout> {
    let contents = Contents::of(items, stack)?;
    let size = contents.items().len();
    // `gridSizeX`: `max(2, ceil(sqrt(size + 1)))`; `gridSizeY`:
    // `ceil((size + 1) / gridSizeX)` — the grid always fits every item, so
    // there is no `+N` overflow count and no twelve-item cap.
    let grid_x = (2usize).max(((size + 1) as f64).sqrt().ceil() as usize);
    let grid_y = ((size + 1) as f64 / grid_x as f64).ceil() as usize;
    // `backgroundWidth`: `gridSizeX * SLOT_SIZE_X + 2 * BORDER_WIDTH`;
    // `backgroundHeight`: `gridSizeY * SLOT_SIZE_Y + 2 * BORDER_WIDTH`;
    // `getHeight`: `backgroundHeight + MARGIN_Y`.
    let width = (grid_x * 18 + 2) as f32;
    let height = (grid_y * 20 + 2 + 4) as f32;
    let mut slots = Vec::with_capacity(grid_x * grid_y);
    for row in 0..grid_y {
        for col in 0..grid_x {
            let at = [x + col as f32 * 18.0 + 1.0, y + row as f32 * 20.0 + 1.0];
            let index = row * grid_x + col;
            slots.push((at, contents.items().get(index).cloned()));
        }
    }
    Some(TooltipLayout {
        width,
        height,
        origin: [x, y],
        slots,
        full: contents.is_full(),
    })
}

#[cfg(test)]
mod tooltip_tests {
    use super::*;
    use std::collections::HashMap;

    /// An item table with no registry entries: a stack with contents still
    /// counts as a bundle (`Contents::of` takes any non-empty contents), and
    /// unknown items stack to 64 — enough for the tooltip's geometry.
    fn items() -> Items {
        crate::items::Items::for_tests(HashMap::new())
    }

    /// The prepared resources, when they are on this machine: only they know
    /// an empty bundle is a bundle at all.
    fn prepared_items() -> Option<Items> {
        crate::items::prepared_items()
    }

    fn bundle_with(counts: &[(&str, u32)]) -> ItemStack {
        let mut bundle = ItemStack::new("minecraft:bundle", 1);
        bundle.data_mut().bundle_contents = counts
            .iter()
            .map(|(item, n)| ItemStack::new(item, *n))
            .collect();
        bundle
    }

    #[test]
    fn the_grid_grows_with_the_contents_and_shows_every_item() {
        let items = items();
        // One stack: `gridSizeX = max(2, ceil(sqrt(2))) = 2`, `gridSizeY = 1`,
        // so a 38 by 26 component: the stack, then one empty slot.
        let layout = tooltip_layout(
            &items,
            &bundle_with(&[("minecraft:stone", 1)]),
            4.0,
            8.0,
            96.0,
        )
        .unwrap();
        assert_eq!((layout.width, layout.height), (38.0, 26.0));
        assert_eq!(layout.origin, [4.0, 8.0]);
        assert!(!layout.full);
        assert_eq!(layout.slots.len(), 2);
        assert_eq!(layout.slots[0].0, [5.0, 9.0]);
        assert_eq!(
            &*layout.slots[0].1.as_ref().unwrap().item,
            "minecraft:stone"
        );
        assert_eq!(layout.slots[1], ([23.0, 9.0], None));
        // Twelve stacks: `ceil(sqrt(13)) = 4` wide, `ceil(13 / 4) = 4` rows —
        // 74 by 86, all twelve shown in row-major order, four empty cells.
        let twelve: Vec<(&str, u32)> = (0..12).map(|_| ("minecraft:stone", 1)).collect();
        let layout = tooltip_layout(&items, &bundle_with(&twelve), 0.0, 0.0, 96.0).unwrap();
        assert_eq!((layout.width, layout.height), (74.0, 86.0));
        assert_eq!(layout.slots.len(), 16);
        assert_eq!(layout.slots[0].0, [1.0, 1.0]);
        assert_eq!(layout.slots[11].0, [55.0, 41.0]);
        assert!(layout.slots[..12].iter().all(|s| s.1.is_some()));
        assert!(layout.slots[12..].iter().all(|s| s.1.is_none()));
        // Thirteen stacks still show all thirteen: no twelve-item cap, no `+N`.
        let mut counts = twelve;
        counts.push(("minecraft:dirt", 2));
        let layout = tooltip_layout(&items, &bundle_with(&counts), 0.0, 0.0, 96.0).unwrap();
        assert_eq!(layout.slots.len(), 16);
        assert_eq!(layout.slots.iter().filter(|s| s.1.is_some()).count(), 13);
        // Something that is not a bundle has no component.
        let dirt = ItemStack::new("minecraft:dirt", 1);
        assert!(tooltip_layout(&items, &dirt, 0.0, 0.0, 96.0).is_none());
    }

    #[test]
    fn a_full_bundle_blocks_its_empty_cells() {
        let items = items();
        // A bundle holding one 64 stack is full: its empty cell is blocked.
        let layout = tooltip_layout(
            &items,
            &bundle_with(&[("minecraft:stone", 64)]),
            0.0,
            0.0,
            96.0,
        )
        .unwrap();
        assert!(layout.full);
        assert_eq!(layout.slots[1].1, None);
    }

    #[test]
    fn an_empty_bundle_is_a_two_by_one_grid() {
        let Some(items) = prepared_items() else {
            return;
        };
        // No items: `gridSizeX = max(2, ceil(sqrt(1))) = 2`, one row, two
        // empty slots — no description, no label, no progress bar.
        let layout = tooltip_layout(&items, &bundle_with(&[]), 4.0, 8.0, 96.0).unwrap();
        assert_eq!((layout.width, layout.height), (38.0, 26.0));
        assert_eq!(layout.slots, vec![([5.0, 9.0], None), ([23.0, 9.0], None)]);
        assert!(!layout.full);
    }
}
