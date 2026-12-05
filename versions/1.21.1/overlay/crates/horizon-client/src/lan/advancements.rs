//! A player's advancements on a server (PlayerAdvancements): on the
//! player's first tick the `minecraft:tick` criteria are met, the
//! advancements they complete grant their recipes (`ServerRecipeBook.addRecipes`,
//! sent as the combined `recipe` packet — 1.21.1 has no
//! `ClientboundRecipeBookAddPacket`) and the advancements the player may see
//! go out in ClientboundUpdateAdvancementsPacket (PlayerAdvancements.flushDirty).
use super::data::{SyncData, json_to_nbt};
use crate::{
    advancements::{Progress, Tree},
    recipe_book::{Category, RecipeIndex, Settings, crafting_category, crafting_station},
};
use horizon_protocol::{
    buf::{Codec, Writer},
    packets::recipes::{Recipe, RecipeBookSettings},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
};

#[derive(Clone)]
pub struct ServerAdvancements {
    tree: std::sync::Arc<Tree>,
    kids: Vec<Vec<usize>>,
    layout: Vec<Option<(i32, f32)>>,
    /// Recipe files by id, as compact JSON text with their ingredient
    /// objects already resolved to flat item lists (`network_recipes`): a
    /// book entry parses its recipe when a player gets it (a few µs), and
    /// the ~1,400 parsed files would keep about 5 MB alive for the server's
    /// whole run.
    pub(super) recipes: BTreeMap<String, Box<str>>,
    displays: RecipeIndex,
    /// RecipeManager.unpackRecipeInfo's group numbers.
    groups: HashMap<String, i32>,
}

/// What the first tick sends: the combined `recipe` packet (INIT, with the
/// book after the tick's grants) and ClientboundUpdateAdvancementsPacket's payload.
pub struct FirstTick {
    /// `ServerRecipeBook.sendInitialRecipeBook`: the whole known book.
    pub recipe_book: Vec<u8>,
    pub update_advancements: Vec<u8>,
    pub granted: Vec<CriterionGrant>,
}

/// A criterion `CriteriaTriggers.TICK` newly granted, for the game to tell the mods.
pub struct CriterionGrant {
    pub advancement: String,
    pub criterion: String,
}

impl ServerAdvancements {
    pub fn load(
        resources: &Path,
        overlay: &horizon_world::loot::PackOverlay,
        recipes: BTreeMap<String, Box<str>>,
        groups: HashMap<String, i32>,
    ) -> Self {
        let tree = Tree::shared(&resources.join("data"), overlay);
        let kids = tree.children();
        let layout = tree.layout();
        Self {
            tree,
            kids,
            layout,
            recipes,
            displays: RecipeIndex::load(resources, overlay),
            groups,
        }
    }

    /// The first tick of a player without advancements: the criteria
    /// `minecraft:tick` meets go into `progress` and the recipes their
    /// advancements reward into `book`. The book goes out as the combined
    /// `recipe` packet (INIT).
    pub fn first_tick(
        &self,
        sync: &SyncData,
        now_millis: i64,
        progress: &mut Progress,
        book: &mut Settings,
    ) -> FirstTick {
        // CriteriaTriggers.TICK: the criteria it meets, and what they complete.
        let mut obtained: Vec<Vec<&str>> = vec![Vec::new(); self.tree.list.len()];
        for (i, a) in self.tree.list.iter().enumerate() {
            for c in &a.criteria {
                if c.trigger == "minecraft:tick" && c.conditions.is_null() {
                    obtained[i].push(&c.name);
                }
            }
        }
        let done: Vec<bool> = self
            .tree
            .list
            .iter()
            .zip(&obtained)
            .map(|(a, got)| {
                !a.requirements.is_empty()
                    && a.requirements
                        .iter()
                        .all(|group| group.iter().any(|c| got.contains(&c.as_str())))
            })
            .collect();
        let date = crate::advancements::date_text(now_millis.div_euclid(1000));
        let mut granted = Vec::new();
        for (a, got) in self.tree.list.iter().zip(&obtained) {
            for c in got {
                if progress.grant(&a.id, c, &date) {
                    granted.push(CriterionGrant {
                        advancement: a.id.clone(),
                        criterion: (*c).to_owned(),
                    });
                }
            }
        }
        // AdvancementRewards.grant: the recipes, in the advancements' order.
        for (i, a) in self.tree.list.iter().enumerate() {
            if !done[i] {
                continue;
            }
            book.add_recipes(&self.displays, &a.rewards.recipes);
        }
        // Vanilla sends the initial book at login
        // (PlayerList.placeNewPlayer) and the tick's grants as ADD; the host
        // sends one INIT here, after the tick's grants, which leaves the
        // client's book identical (the client highlights ADD'ed recipes
        // itself, so the highlights ride in this INIT).
        let recipe_book = Self::initial_recipe_book(book);
        // flushDirty: every advancement the player may see, and its progress.
        let visible = self.tree.visible(&self.kids, |i| done[i]);
        let shown: Vec<usize> = (0..self.tree.list.len()).filter(|i| visible[*i]).collect();
        let mut w = Writer::new();
        w.bool(true); // the first packet resets the client's advancements
        w.varint(shown.len() as i32);
        for &i in &shown {
            self.write_advancement(&mut w, i, sync);
        }
        w.varint(0); // nothing removed
        w.varint(shown.len() as i32);
        for &i in &shown {
            self.write_progress(&mut w, i, |c| {
                obtained[i].contains(&c).then_some(now_millis)
            });
        }
        w.bool(true); // show the advancements
        FirstTick {
            recipe_book,
            update_advancements: w.data,
            granted,
        }
    }

    /// `ServerRecipeBook.sendInitialRecipeBook`: the combined `recipe`
    /// packet, INIT, with the whole known book and the recipes still to
    /// highlight. 1.21.1's only book sync — 1.21.2 split it into
    /// RecipeBookAdd/Remove/Settings.
    pub fn initial_recipe_book(book: &Settings) -> Vec<u8> {
        Self::recipe_packet(
            book,
            0,
            book.recipes.iter().cloned().collect(),
            book.to_be_displayed.iter().cloned().collect(),
        )
    }

    /// `ServerRecipeBook.addRecipes`' packet: ADD with the recipes just
    /// added. None when nothing was added — vanilla only sends when the
    /// added list is non-empty. The packet carries no highlights (vanilla's
    /// `sendRecipes` passes an empty list; the client highlights ADD'ed
    /// recipes itself).
    pub fn recipe_book_add(book: &Settings, added: &[String]) -> Option<Vec<u8>> {
        (!added.is_empty()).then(|| Self::recipe_packet(book, 1, added.to_vec(), Vec::new()))
    }

    /// `ServerRecipeBook.removeRecipes`' packet: REMOVE with the recipes
    /// just removed. Vanilla sends it unconditionally, even for an empty list.
    pub fn recipe_book_remove(book: &Settings, removed: &[String]) -> Vec<u8> {
        Self::recipe_packet(book, 2, removed.to_vec(), Vec::new())
    }

    /// The combined `recipe` packet's bytes: the state, the book settings,
    /// the recipe ids, and the highlights — which the wire only carries for
    /// INIT (`ClientboundRecipePacket` writes them only then).
    fn recipe_packet(
        book: &Settings,
        action: i32,
        keys: Vec<String>,
        highlights: Vec<String>,
    ) -> Vec<u8> {
        let mut books = [(false, false); 4];
        for (i, b) in books.iter_mut().enumerate() {
            *b = (book.open[i], book.filtering[i]);
        }
        let mut w = Writer::new();
        Recipe::write(
            &Recipe {
                action,
                settings: RecipeBookSettings { books },
                keys,
                highlights,
            },
            &mut w,
        );
        w.data
    }

    /// `RecipeManager.getRecipeFromDisplay`: the recipe a display id names.
    /// 1.21.1 has no display ids — its seen-recipe packet carries the recipe
    /// id, and `removeHighlight` is the base `RecipeBook`'s, keyed by it —
    /// so this translation exists only while the seen-recipe packet still
    /// carries a display id (the 1.21.2 form; the packet and its hub call
    /// site are the items for `packets/recipes.rs` and `lan/hub.rs`).
    pub fn recipe_of_display(&self, display: i32) -> Option<&str> {
        self.displays.recipe_of_display(display)
    }

    /// `PlayerAdvancements.reload` (`PlayerList.reloadResources`): the
    /// progress is read again against the new tree (`applyFrom` ignores an
    /// advancement that no longer exists and `AdvancementProgress.update`
    /// drops a criterion it lost), the next `flushDirty` is a first packet
    /// again, and the next `CriteriaTriggers.TICK` meets the new tree's
    /// `minecraft:tick` criteria, rewarding the recipes of the advancements
    /// that complete. The criteria it grants are added to `granted`. Returns
    /// the combined `recipe` packet (ADD) for the recipes those completions
    /// granted, or None when none were granted.
    pub fn reload(
        &self,
        now_millis: i64,
        progress: &mut Progress,
        book: &mut Settings,
        granted: &mut Vec<CriterionGrant>,
    ) -> Option<Vec<u8>> {
        let by_id: HashMap<&str, &crate::advancements::Advancement> =
            self.tree.list.iter().map(|a| (a.id.as_str(), a)).collect();
        progress
            .criteria
            .retain(|id, got| match by_id.get(id.as_str()) {
                Some(a) => {
                    got.retain(|name, _| a.criteria.iter().any(|c| &c.name == name));
                    true
                }
                None => false,
            });
        let date = crate::advancements::date_text(now_millis.div_euclid(1000));
        let mut added = Vec::new();
        for a in &self.tree.list {
            let was_done = progress.done(a);
            for c in &a.criteria {
                if c.trigger == "minecraft:tick"
                    && c.conditions.is_null()
                    && progress.grant(&a.id, &c.name, &date)
                {
                    granted.push(CriterionGrant {
                        advancement: a.id.clone(),
                        criterion: c.name.clone(),
                    });
                }
            }
            if !was_done && progress.done(a) {
                added.extend(book.add_recipes(&self.displays, &a.rewards.recipes).1);
            }
        }
        Self::recipe_book_add(book, &added)
    }

    /// `PlayerAdvancements.flushDirty`: the advancements that became visible
    /// or hidden since `visible` (which it updates; empty before the first
    /// packet, which resets the client's and carries everything visible) and
    /// the progress of the `changed` ones still visible. None when there is
    /// nothing to send.
    pub fn update(
        &self,
        sync: &SyncData,
        progress: &Progress,
        visible: &mut Vec<bool>,
        changed: &BTreeSet<usize>,
        show: bool,
    ) -> Option<Vec<u8>> {
        let n = self.tree.list.len();
        let first = visible.len() != n;
        // flushDirty does nothing unless it is the first packet or progress
        // changed: visibility follows progress alone, and every grant and
        // revoke is in `changed`. This skips walking the whole tree for
        // every player every tick.
        if !first && changed.is_empty() {
            return None;
        }
        let now = self
            .tree
            .visible(&self.kids, |i| progress.done(&self.tree.list[i]));
        let was = |i: usize| !first && visible[i];
        let added: Vec<usize> = (0..n).filter(|&i| now[i] && !was(i)).collect();
        let removed: Vec<usize> = (0..n).filter(|&i| !now[i] && was(i)).collect();
        let progressed: Vec<usize> = if first {
            (0..n).filter(|&i| now[i]).collect()
        } else {
            changed
                .iter()
                .copied()
                .filter(|&i| i < n && now[i])
                .collect()
        };
        *visible = now;
        if !first && added.is_empty() && removed.is_empty() && progressed.is_empty() {
            return None;
        }
        let mut w = Writer::new();
        w.bool(first);
        w.varint(added.len() as i32);
        for &i in &added {
            self.write_advancement(&mut w, i, sync);
        }
        w.varint(removed.len() as i32);
        for &i in &removed {
            w.string(&self.tree.list[i].id);
        }
        w.varint(progressed.len() as i32);
        for &i in &progressed {
            let id = &self.tree.list[i].id;
            self.write_progress(&mut w, i, |c| {
                progress
                    .criteria
                    .get(id)
                    .and_then(|m| m.get(c))
                    .map(|date| crate::advancements::date_millis(date).unwrap_or(0))
            });
        }
        w.bool(show);
        Some(w.data)
    }

    /// `ServerAdvancementManager.get` then `PlayerAdvancements.setSelectedTab`:
    /// `None` when the server has no advancement `id` (the tab is left as it
    /// is), else whether a player may keep it as its tab (a root that has a
    /// display).
    pub fn selectable(&self, id: &str) -> Option<bool> {
        self.tree
            .get(id)
            .map(|a| a.parent.is_none() && a.display.is_some())
    }

    /// Which advancements a player with `progress` may see.
    pub fn visibility(&self, progress: &Progress) -> Vec<bool> {
        self.tree
            .visible(&self.kids, |i| progress.done(&self.tree.list[i]))
    }

    /// `ClientboundUpdateAdvancementsPacket.PositionedAdvancement`.
    fn write_advancement(&self, w: &mut Writer, i: usize, sync: &SyncData) {
        let a = &self.tree.list[i];
        w.string(&a.id);
        w.bool(a.parent.is_some());
        if let Some(p) = &a.parent {
            w.string(p);
        }
        w.bool(a.display.is_some());
        if let Some(d) = &a.display {
            w.nbt(&json_to_nbt(&d.title));
            w.nbt(&json_to_nbt(&d.description));
            w.varint(sync.id("minecraft:item", &d.icon).unwrap_or(0));
            w.varint(1);
            w.varint(0);
            w.varint(0);
            w.varint(match d.frame {
                crate::advancements::Frame::Task => 0,
                crate::advancements::Frame::Challenge => 1,
                crate::advancements::Frame::Goal => 2,
            });
            w.i32(
                i32::from(d.background.is_some())
                    | i32::from(d.show_toast) << 1
                    | i32::from(d.hidden) << 2,
            );
            if let Some(b) = &d.background {
                w.string(b);
            }
        }
        w.varint(a.requirements.len() as i32);
        for group in &a.requirements {
            w.varint(group.len() as i32);
            for c in group {
                w.string(c);
            }
        }
        w.bool(false); // sends_telemetry_event
        let (x, y) = self.layout[i].unwrap_or((0, 0.0));
        w.f32(x as f32);
        w.f32(y);
    }

    /// An `AdvancementProgress`: each criterion and when it was obtained.
    fn write_progress(&self, w: &mut Writer, i: usize, obtained: impl Fn(&str) -> Option<i64>) {
        let a = &self.tree.list[i];
        w.string(&a.id);
        w.varint(a.criteria.len() as i32);
        for c in &a.criteria {
            w.string(&c.name);
            let at = obtained(&c.name);
            w.bool(at.is_some());
            if let Some(at) = at {
                w.i64(at);
            }
        }
    }

    /// The recipe's display for ClientboundPlaceGhostRecipePacket (the
    /// recipes the book lists). 1.21.1's packet carries the recipe id, not a
    /// display; this display form is the 1.21.2 packet's, kept while the
    /// packet type still carries it (the items for `packets/recipes.rs` and
    /// `lan/hub.rs` own that change).
    pub fn ghost_display(
        &self,
        id: &str,
        sync: &SyncData,
    ) -> Option<horizon_protocol::packets::recipes::RecipeDisplay> {
        // A recipe with several displays has no ghost here (PlaceRecipe is
        // not this change's): only a single-display recipe's entry is used.
        if self.displays.display_ids(id).len() != 1 {
            return None;
        }
        let bytes = self.book_entries(id, sync, 0).into_iter().next()?;
        let mut r = horizon_protocol::buf::Reader::new(&bytes);
        horizon_protocol::packets::recipes::RecipeBookEntry::read(&mut r)
            .ok()
            .map(|e| e.display)
    }

    /// ClientboundRecipeBookAddPacket.Entry for each display of a recipe:
    /// highlighted, and with a notification unless the recipe turns it off.
    fn book_entries(&self, id: &str, sync: &SyncData, flags: i8) -> Vec<Vec<u8>> {
        let ids = self.displays.display_ids(id);
        let Some(r) = self
            .recipes
            .get(id)
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
        else {
            return Vec::new();
        };
        let r = &r;
        if r["type"].as_str() == Some("minecraft:crafting_transmute") {
            return self
                .transmute_entries(r, ids, sync, flags)
                .unwrap_or_default();
        }
        if ids.len() != 1 {
            // Special recipes have no display.
            return Vec::new();
        }
        let kind = r["type"].as_str().unwrap_or("");
        let item = |n: &str| sync.id("minecraft:item", n);
        let slot = |n: &str| sync.id("minecraft:slot_display", n).unwrap_or(0);
        let mut w = Writer::new();
        w.varint(ids.start);
        // The ingredients' TagSlotDisplays, an empty cell as an empty slot.
        let slots = |w: &mut Writer, cells: &[Option<&Value>]| {
            w.varint(cells.len() as i32);
            for cell in cells {
                match cell {
                    Some(v) => {
                        w.varint(slot("minecraft:tag"));
                        holder_set(w, v, &item);
                    }
                    None => w.varint(slot("minecraft:empty")),
                }
            }
        };
        // The result as its ItemStackSlotDisplay, the station as its item.
        let result = |w: &mut Writer| {
            w.varint(slot("minecraft:item_stack"));
            w.varint(
                item(
                    horizon_world::loot::recipe_result_id(&r["result"]).unwrap_or("minecraft:air"),
                )
                .unwrap_or(0),
            );
            w.varint(r["result"]["count"].as_i64().unwrap_or(1) as i32);
            w.varint(0);
            w.varint(0);
        };
        let station = |w: &mut Writer, name: &str| {
            w.varint(slot("minecraft:item"));
            w.varint(item(name).unwrap_or(0));
        };
        // The display, then the ingredients the craftable filter checks and
        // the category of the tab that lists it.
        let (category, placed): (&str, Vec<&Value>) = match kind {
            "minecraft:crafting_shaped" => {
                let pattern = shrink(r["pattern"].as_array().map_or(&[][..], |p| p));
                let (width, height) = (pattern.first().map_or(0, Vec::len), pattern.len());
                w.varint(sync.id("minecraft:recipe_display", kind).unwrap_or(0));
                w.varint(width as i32);
                w.varint(height as i32);
                let cells: Vec<Option<&Value>> = pattern
                    .iter()
                    .flatten()
                    .map(|c| (*c != ' ').then(|| &r["key"][c.to_string()]))
                    .collect();
                slots(&mut w, &cells);
                result(&mut w);
                station(&mut w, "minecraft:crafting_table");
                let placed = cells.iter().flatten().copied().collect();
                (
                    crafting_category(r["category"].as_str().unwrap_or("")).name(),
                    placed,
                )
            }
            "minecraft:crafting_shapeless" => {
                w.varint(sync.id("minecraft:recipe_display", kind).unwrap_or(0));
                let cells: Vec<Option<&Value>> = r["ingredients"]
                    .as_array()
                    .map_or(Vec::new(), |a| a.iter().map(Some).collect());
                slots(&mut w, &cells);
                result(&mut w);
                station(&mut w, "minecraft:crafting_table");
                let placed = cells.iter().flatten().copied().collect();
                (
                    crafting_category(r["category"].as_str().unwrap_or("")).name(),
                    placed,
                )
            }
            // AbstractCookingRecipe.display: the furnace, blast furnace,
            // smoker and campfire share one FurnaceRecipeDisplay; only the
            // station and the category differ.
            "minecraft:smelting"
            | "minecraft:blasting"
            | "minecraft:smoking"
            | "minecraft:campfire_cooking" => {
                w.varint(
                    sync.id("minecraft:recipe_display", "minecraft:furnace")
                        .unwrap_or(0),
                );
                w.varint(slot("minecraft:tag"));
                holder_set(&mut w, &r["ingredient"], &item);
                w.varint(slot("minecraft:any_fuel"));
                result(&mut w);
                station(&mut w, crafting_station(kind));
                w.varint(r["cookingtime"].as_i64().unwrap_or(0) as i32);
                w.f32(r["experience"].as_f64().unwrap_or(0.0) as f32);
                (cooking_category(kind, r), vec![&r["ingredient"]])
            }
            _ => return Vec::new(),
        };
        self.entry_tail(&mut w, r, sync, category, &placed, flags);
        vec![w.data]
    }

    /// An entry's end: the group, the recipe book category, the placement's
    /// ingredients and the flags.
    fn entry_tail(
        &self,
        w: &mut Writer,
        r: &Value,
        sync: &SyncData,
        category: &str,
        placed: &[&Value],
        flags: i8,
    ) {
        let item = |n: &str| sync.id("minecraft:item", n);
        match r["group"].as_str().and_then(|g| self.groups.get(g)) {
            Some(g) => w.varint(g + 1),
            None => w.varint(0),
        }
        let category = format!("minecraft:{category}");
        w.varint(
            sync.id("minecraft:recipe_book_category", &category)
                .unwrap_or(0),
        );
        w.bool(true);
        w.varint(placed.len() as i32);
        for v in placed {
            holder_set(w, v, &item);
        }
        // The notification only where the recipe shows one.
        let notify = r["show_notification"].as_bool().unwrap_or(true);
        w.i8(if notify { flags } else { flags & !1 });
    }

    /// `TransmuteRecipe.display`: one `ShapelessCraftingRecipeDisplay` per
    /// material count from the recipe's minimum to its maximum, the input
    /// then that many materials, its `resultDisplay`, the crafting table; the
    /// placement (`placementInfo`) is the input and the most materials. All
    /// or nothing: a form this cannot write, or a count that is not the
    /// recipe's display ids, gives no entry at all.
    fn transmute_entries(
        &self,
        r: &Value,
        ids: std::ops::Range<i32>,
        sync: &SyncData,
        flags: i8,
    ) -> Option<Vec<Vec<u8>>> {
        let (min, max) = crate::crafting::transmute_material_bounds(r.get("material_count"));
        if (max + 1).checked_sub(min)? != ids.len() {
            return None;
        }
        let item = |n: &str| sync.id("minecraft:item", n);
        let slot = |n: &str| sync.id("minecraft:slot_display", n);
        let (input, material) = (&r["input"], &r["material"]);
        let holder = |v: &Value| matches!(v, Value::String(_));
        if !holder(input) || !holder(material) {
            return None;
        }
        // TransmuteResult: an item (or none: the input's own items), a count
        // (1) and components, which this does not write.
        let result = &r["result"];
        if result
            .get("components")
            .is_some_and(|c| !c.as_object().is_some_and(|o| o.is_empty()))
        {
            return None;
        }
        let base = result["count"].as_i64().unwrap_or(1) as i32;
        let add = r["add_material_count_to_result"].as_bool().unwrap_or(false);
        let result_items: Vec<i32> = match result["id"].as_str() {
            Some(id) => vec![item(id)?],
            // Composite over the input's items, in the order clients get the tag.
            None => match input.as_str()? {
                tag if tag.starts_with('#') => {
                    let name = &tag[1..];
                    sync.tags
                        .registries
                        .iter()
                        .find(|t| t.registry == "minecraft:item")?
                        .tags
                        .iter()
                        .find(|t| t.name == name)?
                        .ids
                        .clone()
                }
                one => vec![item(one)?],
            },
        };
        let (shapeless, tag, empty_stack) = (
            sync.id("minecraft:recipe_display", "minecraft:crafting_shapeless")?,
            slot("minecraft:tag")?,
            slot("minecraft:item_stack")?,
        );
        let (composite, item_slot) = (slot("minecraft:composite")?, slot("minecraft:item")?);
        let table = item("minecraft:crafting_table")?;
        let category = crafting_category(r["category"].as_str().unwrap_or("")).name();
        let placed: Vec<&Value> = std::iter::once(input)
            .chain(std::iter::repeat_n(material, max))
            .collect();
        let mut entries = Vec::with_capacity(ids.len());
        for (n, id) in (min..=max).zip(ids) {
            let mut w = Writer::new();
            w.varint(id);
            w.varint(shapeless);
            w.varint(n as i32 + 1);
            for v in std::iter::once(input).chain(std::iter::repeat_n(material, n)) {
                w.varint(tag);
                holder_set(&mut w, v, &item);
            }
            // computeResultSize: the materials added to the count, or not.
            let count = if add { n as i32 + base } else { base };
            let stack = |w: &mut Writer, id: i32| {
                w.varint(empty_stack);
                w.varint(id);
                w.varint(count);
                w.varint(0);
                w.varint(0);
            };
            match result["id"].as_str() {
                Some(_) => stack(&mut w, result_items[0]),
                None => {
                    w.varint(composite);
                    w.varint(result_items.len() as i32);
                    for &id in &result_items {
                        stack(&mut w, id);
                    }
                }
            }
            w.varint(item_slot);
            w.varint(table);
            self.entry_tail(&mut w, r, sync, category, &placed, flags);
            entries.push(w.data);
        }
        Some(entries)
    }
}

/// ClientboundRecipeBookAddPacket.Entry flags: notification, highlight.
/// Only the book-entries tests still build entries with them.
#[cfg(test)]
const NOTIFY_AND_HIGHLIGHT: i8 = 1 | 2;

/// `SmeltingRecipe.recipeBookCategory` and the other cooking recipes': the
/// category of the station's book, from the recipe's `CookingBookCategory`.
fn cooking_category(kind: &str, r: &Value) -> &'static str {
    let category = match kind {
        // BlastingRecipe: a blocks tab, and one misc tab for the rest.
        "minecraft:blasting" => match r["category"].as_str() {
            Some("blocks") => Category::BlastBlocks,
            _ => Category::BlastMisc,
        },
        "minecraft:smoking" => Category::SmokerFood,
        // CampfireCookingRecipe: its own category, which no book's tab lists.
        "minecraft:campfire_cooking" => return "campfire",
        // SmeltingRecipe: blocks, food and misc, the default.
        _ => match r["category"].as_str() {
            Some("food") => Category::FurnaceFood,
            Some("blocks") => Category::FurnaceBlocks,
            _ => Category::FurnaceMisc,
        },
    };
    category.name()
}

/// ShapedRecipePattern.shrink: the pattern without blank border rows and columns.
fn shrink(rows: &[Value]) -> Vec<Vec<char>> {
    let rows: Vec<Vec<char>> = rows
        .iter()
        .map(|r| r.as_str().unwrap_or("").chars().collect())
        .collect();
    let used = |r: &Vec<char>| r.iter().any(|c| *c != ' ');
    let (Some(top), Some(bottom)) = (rows.iter().position(used), rows.iter().rposition(used))
    else {
        return Vec::new();
    };
    let rows = &rows[top..=bottom];
    let left = rows
        .iter()
        .filter_map(|r| r.iter().position(|c| *c != ' '))
        .min()
        .unwrap_or(0);
    let right = rows
        .iter()
        .filter_map(|r| r.iter().rposition(|c| *c != ' '))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|r| {
            (left..=right)
                .map(|x| r.get(x).copied().unwrap_or(' '))
                .collect()
        })
        .collect()
}

/// ByteBufCodecs.holderSet for an ingredient: a tag by name, or the items.
/// An item the registries do not know is left out, not sent as id 0.
fn holder_set(w: &mut Writer, v: &Value, item: &dyn Fn(&str) -> Option<i32>) {
    match v {
        Value::String(s) if s.starts_with('#') => {
            w.varint(0);
            w.string(&s[1..]);
        }
        Value::String(s) => match item(s) {
            Some(id) => {
                w.varint(2);
                w.varint(id);
            }
            None => w.varint(1),
        },
        Value::Array(a) => {
            let ids: Vec<i32> = a.iter().filter_map(|s| item(s.as_str()?)).collect();
            w.varint(ids.len() as i32 + 1);
            for id in ids {
                w.varint(id);
            }
        }
        _ => w.varint(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_protocol::{
        buf::Reader,
        item::Stack,
        packets::recipes::{HolderSet, Recipe, RecipeBookEntry, RecipeDisplay, SlotDisplay},
    };
    use std::path::PathBuf;

    /// The registries `book_entries` looks up, in the game's order
    /// (`RecipeBookCategories` and the two display registries).
    const REGISTRIES: &str = r#"{
      "minecraft:item": {"entries": {
        "minecraft:raw_copper": {"protocol_id": 0},
        "minecraft:copper_ingot": {"protocol_id": 1},
        "minecraft:redstone_ore": {"protocol_id": 2},
        "minecraft:redstone": {"protocol_id": 3},
        "minecraft:furnace": {"protocol_id": 4},
        "minecraft:blast_furnace": {"protocol_id": 5}
      }},
      "minecraft:slot_display": {"entries": {
        "minecraft:empty": {"protocol_id": 0},
        "minecraft:any_fuel": {"protocol_id": 1},
        "minecraft:with_any_potion": {"protocol_id": 2},
        "minecraft:only_with_component": {"protocol_id": 3},
        "minecraft:item": {"protocol_id": 4},
        "minecraft:item_stack": {"protocol_id": 5},
        "minecraft:tag": {"protocol_id": 6},
        "minecraft:dyed": {"protocol_id": 7},
        "minecraft:smithing_trim": {"protocol_id": 8},
        "minecraft:with_remainder": {"protocol_id": 9},
        "minecraft:composite": {"protocol_id": 10}
      }},
      "minecraft:recipe_display": {"entries": {
        "minecraft:crafting_shapeless": {"protocol_id": 0},
        "minecraft:crafting_shaped": {"protocol_id": 1},
        "minecraft:furnace": {"protocol_id": 2},
        "minecraft:stonecutter": {"protocol_id": 3},
        "minecraft:smithing": {"protocol_id": 4}
      }},
      "minecraft:recipe_book_category": {"entries": {
        "minecraft:crafting_building_blocks": {"protocol_id": 0},
        "minecraft:crafting_redstone": {"protocol_id": 1},
        "minecraft:crafting_equipment": {"protocol_id": 2},
        "minecraft:crafting_misc": {"protocol_id": 3},
        "minecraft:furnace_food": {"protocol_id": 4},
        "minecraft:furnace_blocks": {"protocol_id": 5},
        "minecraft:furnace_misc": {"protocol_id": 6},
        "minecraft:blast_furnace_blocks": {"protocol_id": 7},
        "minecraft:blast_furnace_misc": {"protocol_id": 8},
        "minecraft:smoker_food": {"protocol_id": 9},
        "minecraft:stonecutter": {"protocol_id": 10},
        "minecraft:smithing": {"protocol_id": 11},
        "minecraft:campfire": {"protocol_id": 12}
      }}
    }"#;

    /// A resources dir with those registries and the given recipe files.
    fn resources(name: &str, recipes: &[(&str, &str)]) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("horizon-recipe-book-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("data/minecraft/recipe");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(root.join("registries.json"), REGISTRIES).unwrap();
        std::fs::write(root.join("items.json"), "{}").unwrap();
        for (id, json) in recipes {
            std::fs::write(dir.join(format!("{id}.json")), json).unwrap();
        }
        root
    }

    /// The server's sync over `root`, and the one entry of `id` read back as
    /// the client's `RecipeBookEntry::read` reads it.
    fn entry(root: &std::path::Path, id: &str) -> (SyncData, RecipeBookEntry) {
        let sync = SyncData::load(root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        let entries = sync
            .advancements
            .book_entries(id, &sync, NOTIFY_AND_HIGHLIGHT);
        assert_eq!(entries.len(), 1, "{id} has one display");
        let mut r = Reader::new(&entries[0]);
        let entry = RecipeBookEntry::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the entry ends with its flags");
        (sync, entry)
    }

    /// A shaped recipe whose key uses one of NeoForge's ingredient shapes
    /// reaches the client with the shape's items, not an empty list.
    #[test]
    fn a_neoforge_ingredient_in_the_key_reaches_the_client_with_items() {
        let root = resources(
            "compound_key",
            &[(
                "compound_key",
                r#"{"type":"minecraft:crafting_shaped",
                "pattern":["X"],
                "key":{"X":{"type":"neoforge:compound","children":["minecraft:raw_copper","minecraft:redstone"]}},
                "result":{"id":"minecraft:copper_ingot"}}"#,
            )],
        );
        let (sync, e) = entry(&root, "minecraft:compound_key");
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        let raw = item("minecraft:raw_copper");
        let redstone = item("minecraft:redstone");
        let req = e.requirements.as_ref().unwrap();
        assert_eq!(req.len(), 1, "one cell: {req:?}");
        match &req[0] {
            HolderSet::Items(items) => {
                assert!(
                    items.contains(&raw) && items.contains(&redstone),
                    "the compound's items: {items:?}"
                );
            }
            other => panic!("not an item list: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A recipe whose ingredient kind no loader knows stays out of the book:
    /// the server does not load it, and an empty ingredient slot in its
    /// place would mislead the client.
    /// The shared probe: a recipe the player crafts is learned by the
    /// name the crafting copy hands out, and rejoining sends what the
    /// book knows.
    fn crafted_recipe_reaches_the_book(name: &str, pack: bool) {
        let shaped = r#"{"type":"minecraft:crafting_shaped","pattern":["X"],
            "key":{"X":"minecraft:raw_copper"},
            "result":{"id":"minecraft:copper_ingot"}}"#;
        let root = if pack {
            resources(name, &[])
        } else {
            resources(name, &[(name, shaped)])
        };
        let packs = pack.then(|| {
            vec![(
                format!("recipe/minecraft:{name}"),
                vec![shaped.as_bytes().to_vec()],
            )]
        });
        let overlay = match &packs {
            Some(p) => horizon_world::loot::PackOverlay { files: p },
            None => horizon_world::loot::PackOverlay::NONE,
        };
        let sync = SyncData::load(&root, &overlay).unwrap();
        // What the craft hands the book: find_with over the crafting
        // copy, the way award_crafted calls it.
        let items = crate::items::Items::catalog(&root, &overlay).unwrap();
        let recipes = crate::crafting::Recipes::load(&root, &items, &overlay).unwrap();
        let grid = vec![Some(horizon_items::items::ItemStack {
            item: "minecraft:raw_copper".into(),
            count: 1,
            damage: 0,
            extra: None,
        })];
        let (found, _) = recipes
            .find_with(&grid, 1, &|_| None)
            .unwrap_or_else(|| panic!("{name}: the recipe matches a grid"));
        assert_eq!(
            found, name,
            "{name}: the crafting copy names it bare, folder and pack alike"
        );
        // The book learns what the craft awards; rejoining would send it
        // (the pin's combined `recipe` packet is not sent yet, so the book
        // itself is the check: the recipe is in its known set).
        let mut book = crate::recipe_book::Settings::default();
        let (_, unlocked) = book.add_recipes(&sync.advancements.displays, &[found.to_owned()]);
        assert_eq!(
            unlocked,
            [format!("minecraft:{name}")],
            "{name}: the book knows it under its whole id"
        );
        assert!(
            book.recipes.contains(&format!("minecraft:{name}")),
            "{name}: the crafted recipe is in the book after rejoining"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_recipe_unlocked_by_crafting_shows_in_the_book() {
        crafted_recipe_reaches_the_book("folder_recipe", false);
    }

    #[test]
    fn a_pack_recipe_unlocked_by_crafting_shows_in_the_book() {
        crafted_recipe_reaches_the_book("pack_recipe", true);
    }

    #[test]
    fn an_owned_content_recipe_reaches_the_client_book() {
        let recipe = r#"{"type":"minecraft:crafting_shapeless","ingredients":["minecraft:raw_copper"],"result":{"id":"minecraft:copper_ingot","count":2}}"#;
        let root = resources("content_namespace", &[("control", recipe)]);
        let dir = root.join("data/recipe_pilot/recipe");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("press.json"), recipe).unwrap();
        for marker in [
            horizon_items::content_namespaces::MARKER,
            horizon_items::content_namespaces::MOD_IDS_MARKER,
        ] {
            std::fs::write(root.join(marker), br#"["recipe_pilot"]"#).unwrap();
        }
        let (sync, e) = entry(&root, "recipe_pilot:press");
        assert_eq!(
            e.id,
            sync.advancements
                .displays
                .first_display("recipe_pilot:press")
                .unwrap()
        );
        match e.display {
            RecipeDisplay::Shapeless { result, .. } => {
                assert_eq!(result, SlotDisplay::ItemStack(Stack::new(1, 2)));
            }
            other => panic!("not a shapeless content recipe: {other:?}"),
        }
        let _ = entry(&root, "minecraft:control");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_recipe_with_an_unknown_ingredient_kind_stays_out_of_the_book() {
        let root = resources(
            "mymod_kind",
            &[(
                "mymod_kind",
                r#"{"type":"minecraft:crafting_shaped",
                "pattern":["X"],
                "key":{"X":{"type":"mymod:x"}},
                "result":{"id":"minecraft:copper_ingot"}}"#,
            )],
        );
        let sync = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        assert!(
            !sync
                .advancements
                .recipes
                .contains_key("minecraft:mymod_kind"),
            "the network copy drops the recipe"
        );
        assert!(
            sync.advancements
                .book_entries("minecraft:mymod_kind", &sync, NOTIFY_AND_HIGHLIGHT)
                .is_empty()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// One stack of a 1.21.1 `UpdateRecipes` packet: its count and item.
    /// The packet's stacks carry no components, so any added or removed
    /// component is a failure.
    fn read_stack(r: &mut Reader) -> (i32, i32) {
        let count = r.varint().unwrap();
        let item = r.varint().unwrap();
        assert_eq!(r.varint().unwrap(), 0, "no added components");
        assert_eq!(r.varint().unwrap(), 0, "no removed components");
        (item, count)
    }

    /// `Ingredient.CONTENTS_STREAM_CODEC`: the stacks' items.
    fn read_ingredient(r: &mut Reader) -> Vec<i32> {
        let n = r.varint().unwrap();
        (0..n).map(|_| read_stack(r).0).collect()
    }

    /// The smelting and the stonecutting holders read a NeoForge shape's
    /// items too, not an empty slot: UpdateRecipes carries them.
    #[test]
    fn update_recipes_sends_a_neoforge_shapes_items() {
        let root = resources(
            "compound_sets",
            &[
                (
                    "compound_smelting",
                    r#"{"type":"minecraft:smelting",
                    "ingredient":{"type":"neoforge:compound","children":["minecraft:raw_copper","minecraft:redstone"]},
                    "result":{"id":"minecraft:copper_ingot"}}"#,
                ),
                (
                    "compound_stonecutting",
                    r#"{"type":"minecraft:stonecutting",
                    "ingredient":{"type":"neoforge:compound","children":["minecraft:raw_copper"]},
                    "result":{"id":"minecraft:copper_ingot"}}"#,
                ),
            ],
        );
        let sync = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        let raw = item("minecraft:raw_copper");
        let redstone = item("minecraft:redstone");
        let mut r = Reader::new(&sync.recipes);
        // The holders: the smelting recipe's ingredient and the
        // stonecutting recipe's, each holding the compound's items.
        let mut furnace_input = None;
        let mut stone_input = None;
        for _ in 0..r.varint().unwrap() {
            let id = r.string(32767).unwrap();
            match r.varint().unwrap() {
                15 => {
                    let _group = r.string(32767).unwrap();
                    let _category = r.varint().unwrap();
                    furnace_input = Some(read_ingredient(&mut r));
                    let _result = read_stack(&mut r);
                    let _experience = r.f32().unwrap();
                    let _time = r.varint().unwrap();
                }
                19 => {
                    let _group = r.string(32767).unwrap();
                    stone_input = Some(read_ingredient(&mut r));
                    let _result = read_stack(&mut r);
                }
                other => panic!("unexpected serializer {other} for {id}"),
            }
        }
        assert_eq!(r.remaining(), 0, "the packet ends with its holders");
        let ids = furnace_input.expect("the smelting recipe is sent");
        assert!(
            ids.contains(&raw) && ids.contains(&redstone),
            "the compound's items in the smelting ingredient: {ids:?}"
        );
        let ids = stone_input.expect("the stonecutting recipe is sent");
        assert_eq!(
            ids,
            [raw],
            "the compound's one item in the stonecutting ingredient: {ids:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The stonecutter's recipes go out in registration order (path, then
    /// namespace): a guest's button picks by position in the host's list,
    /// which keeps that order too.
    #[test]
    fn update_recipes_lists_the_stonecutter_in_registration_order() {
        let cut = |input: &str| {
            format!(
                r#"{{"type":"minecraft:stonecutting","ingredient":"{input}",
                "result":{{"id":"minecraft:copper_ingot"}}}}"#
            )
        };
        let vanilla = cut("minecraft:raw_copper");
        let root = resources("stonecutter_order", &[("z_cut", vanilla.as_str())]);
        let packs = [(
            "recipe/pack:a_cut".to_owned(),
            vec![cut("minecraft:redstone").into_bytes()],
        )];
        let sync =
            SyncData::load(&root, &horizon_world::loot::PackOverlay { files: &packs }).unwrap();
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        let mut r = Reader::new(&sync.recipes);
        // The holders in registration order: the stonecutting ones, each
        // its input's items.
        let mut inputs = Vec::new();
        for _ in 0..r.varint().unwrap() {
            let id = r.string(32767).unwrap();
            match r.varint().unwrap() {
                19 => {
                    let _group = r.string(32767).unwrap();
                    inputs.push(read_ingredient(&mut r));
                    let _result = read_stack(&mut r);
                }
                other => panic!("unexpected serializer {other} for {id}"),
            }
        }
        assert_eq!(r.remaining(), 0, "the packet ends with its holders");
        assert_eq!(
            inputs,
            [
                vec![item("minecraft:redstone")],
                vec![item("minecraft:raw_copper")]
            ]
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `update_recipes` writes 1.21.1's holders: one recipe of each kind
    /// the packet carries, read back field for field.
    #[test]
    fn update_recipes_writes_1_21_1_holders() {
        let root = resources(
            "holders",
            &[
                (
                    "shaped",
                    r#"{"type":"minecraft:crafting_shaped","pattern":["XX","X "],
                    "key":{"X":"minecraft:raw_copper"},
                    "result":{"id":"minecraft:copper_ingot","count":2},
                    "group":"g","category":"equipment","show_notification":false}"#,
                ),
                (
                    "shapeless",
                    r#"{"type":"minecraft:crafting_shapeless",
                    "ingredients":["minecraft:raw_copper","minecraft:redstone"],
                    "result":{"id":"minecraft:copper_ingot"},"category":"misc"}"#,
                ),
                (
                    "smelting",
                    r#"{"type":"minecraft:smelting","ingredient":"minecraft:raw_copper",
                    "result":{"id":"minecraft:copper_ingot"},
                    "experience":0.7,"cookingtime":200,"category":"food"}"#,
                ),
                (
                    "blasting",
                    r#"{"type":"minecraft:blasting","ingredient":"minecraft:redstone",
                    "result":{"id":"minecraft:copper_ingot"}}"#,
                ),
                (
                    "stonecutting",
                    r#"{"type":"minecraft:stonecutting","ingredient":"minecraft:raw_copper",
                    "result":{"id":"minecraft:copper_ingot","count":2}}"#,
                ),
                (
                    "transform",
                    r#"{"type":"minecraft:smithing_transform","template":"minecraft:raw_copper",
                    "base":"minecraft:redstone","addition":"minecraft:copper_ingot",
                    "result":{"id":"minecraft:raw_copper"}}"#,
                ),
                (
                    "trim",
                    r#"{"type":"minecraft:smithing_trim","template":"minecraft:raw_copper",
                    "base":"minecraft:redstone","addition":"minecraft:copper_ingot"}"#,
                ),
                (
                    "repair",
                    r#"{"type":"minecraft:crafting_special_repairitem","category":"misc"}"#,
                ),
                (
                    "pot",
                    r#"{"type":"minecraft:crafting_decorated_pot","category":"misc"}"#,
                ),
            ],
        );
        let sync = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        let raw = item("minecraft:raw_copper");
        let ingot = item("minecraft:copper_ingot");
        let red = item("minecraft:redstone");
        let mut r = Reader::new(&sync.recipes);
        assert_eq!(r.varint().unwrap(), 9, "one holder per recipe");
        // Registration order is path, then namespace: blasting, pot,
        // repair, shaped, shapeless, smelting, stonecutting, transform,
        // trim.
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:blasting");
        assert_eq!(r.varint().unwrap(), 16, "blasting's serializer");
        assert_eq!(r.string(32767).unwrap(), "", "no group");
        assert_eq!(r.varint().unwrap(), 2, "misc cooking category");
        assert_eq!(read_ingredient(&mut r), [red]);
        assert_eq!(read_stack(&mut r), (ingot, 1));
        assert_eq!(r.f32().unwrap(), 0.0, "no experience");
        assert_eq!(r.varint().unwrap(), 100, "blasting's default time");
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:pot");
        assert_eq!(r.varint().unwrap(), 22, "the decorated pot's serializer");
        assert_eq!(r.varint().unwrap(), 3, "misc crafting category");
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:repair");
        assert_eq!(r.varint().unwrap(), 14, "repair's serializer");
        assert_eq!(r.varint().unwrap(), 3, "misc crafting category");
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:shaped");
        assert_eq!(r.varint().unwrap(), 0, "shaped's serializer");
        assert_eq!(r.string(32767).unwrap(), "g");
        assert_eq!(r.varint().unwrap(), 2, "equipment");
        assert_eq!(r.varint().unwrap(), 2, "width");
        assert_eq!(r.varint().unwrap(), 2, "height");
        assert_eq!(read_ingredient(&mut r), [raw]);
        assert_eq!(read_ingredient(&mut r), [raw]);
        assert_eq!(read_ingredient(&mut r), [raw]);
        assert!(read_ingredient(&mut r).is_empty(), "the space is empty");
        assert_eq!(read_stack(&mut r), (ingot, 2));
        assert!(!r.bool().unwrap(), "no notification");
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:shapeless");
        assert_eq!(r.varint().unwrap(), 1, "shapeless's serializer");
        assert_eq!(r.string(32767).unwrap(), "", "no group");
        assert_eq!(r.varint().unwrap(), 3, "misc crafting category");
        assert_eq!(r.varint().unwrap(), 2, "two ingredients");
        assert_eq!(read_ingredient(&mut r), [raw]);
        assert_eq!(read_ingredient(&mut r), [red]);
        assert_eq!(read_stack(&mut r), (ingot, 1));
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:smelting");
        assert_eq!(r.varint().unwrap(), 15, "smelting's serializer");
        assert_eq!(r.string(32767).unwrap(), "", "no group");
        assert_eq!(r.varint().unwrap(), 0, "food");
        assert_eq!(read_ingredient(&mut r), [raw]);
        assert_eq!(read_stack(&mut r), (ingot, 1));
        assert_eq!(r.f32().unwrap(), 0.7, "experience");
        assert_eq!(r.varint().unwrap(), 200, "cooking time");
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:stonecutting");
        assert_eq!(r.varint().unwrap(), 19, "stonecutting's serializer");
        assert_eq!(r.string(32767).unwrap(), "", "no group");
        assert_eq!(read_ingredient(&mut r), [raw]);
        assert_eq!(read_stack(&mut r), (ingot, 2));
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:transform");
        assert_eq!(r.varint().unwrap(), 20, "smithing transform's serializer");
        assert_eq!(read_ingredient(&mut r), [raw], "template");
        assert_eq!(read_ingredient(&mut r), [red], "base");
        assert_eq!(read_ingredient(&mut r), [ingot], "addition");
        assert_eq!(read_stack(&mut r), (raw, 1));
        let id = r.string(32767).unwrap();
        assert_eq!(id, "minecraft:trim");
        assert_eq!(r.varint().unwrap(), 21, "smithing trim's serializer");
        assert_eq!(read_ingredient(&mut r), [raw], "template");
        assert_eq!(read_ingredient(&mut r), [red], "base");
        assert_eq!(read_ingredient(&mut r), [ingot], "addition");
        assert_eq!(r.remaining(), 0, "the packet ends with its holders");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A world's own load over the data its packs gave (`SyncData::load_over`, which keeps
    /// that data's recipes) sends what a full read of the same packs sends: their recipes too.
    #[test]
    fn a_world_load_over_its_packs_data_sends_what_a_full_read_does() {
        let cut = |input: &str| {
            format!(
                r#"{{"type":"minecraft:stonecutting","ingredient":"{input}",
                "result":{{"id":"minecraft:copper_ingot"}}}}"#
            )
        };
        let vanilla_cut = cut("minecraft:raw_copper");
        let root = resources("load_over", &[("z_cut", vanilla_cut.as_str())]);
        let packs = [(
            "recipe/pack:a_cut".to_owned(),
            vec![cut("minecraft:redstone").into_bytes()],
        )];
        let overlay = horizon_world::loot::PackOverlay { files: &packs };
        let vanilla = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        let packed = SyncData::load(&root, &overlay).unwrap();
        let over = SyncData::load_over(&root, &overlay, None, &packed).unwrap();
        let full = SyncData::load_with_kept(&root, &overlay, None, Some(&packed)).unwrap();
        assert_ne!(full.recipes, vanilla.recipes, "the pack's recipe is sent");
        assert_eq!(over.recipes, full.recipes);
        assert_eq!(over.advancements.recipes, full.advancements.recipes);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `RecipeManager.getRecipeFromDisplay`, which
    /// `handleRecipeBookSeenRecipePacket` asks: the display ids are numbered
    /// over the recipes in id order, so display 0 is the first recipe and the
    /// id past the last display names nothing.
    #[test]
    fn a_display_id_names_the_recipe_it_was_numbered_for() {
        let root = resources(
            "seen_display",
            &[
                (
                    "aaa_shaped",
                    r#"{"type":"minecraft:crafting_shaped","pattern":["X"],
                        "key":{"X":"minecraft:raw_copper"},
                        "result":{"id":"minecraft:copper_ingot"}}"#,
                ),
                (
                    "bbb_smelting",
                    r#"{"type":"minecraft:smelting","cookingtime":200,"experience":0.7,
                        "ingredient":"minecraft:raw_copper",
                        "result":{"id":"minecraft:copper_ingot"}}"#,
                ),
            ],
        );
        let sync = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        assert_eq!(
            sync.advancements.recipe_of_display(0),
            Some("minecraft:aaa_shaped")
        );
        assert_eq!(
            sync.advancements.recipe_of_display(1),
            Some("minecraft:bbb_smelting")
        );
        assert_eq!(
            sync.advancements.recipe_of_display(2),
            None,
            "past the last display"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn smelting_reaches_the_furnace_book() {
        let root = resources(
            "smelting",
            &[(
                "copper_ingot_from_smelting_raw_copper",
                r#"{"type":"minecraft:smelting","cookingtime":200,"experience":0.7,
                    "group":"copper_ingot","ingredient":"minecraft:raw_copper",
                    "result":{"id":"minecraft:copper_ingot"}}"#,
            )],
        );
        let (sync, e) = entry(&root, "minecraft:copper_ingot_from_smelting_raw_copper");
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        // The fixture's only recipe: display ids are numbered over the sorted ids.
        assert_eq!(e.id, 0);
        assert_eq!(
            e.category,
            sync.id("minecraft:recipe_book_category", "minecraft:furnace_misc")
                .unwrap()
        );
        assert_eq!(e.group, 1, "copper_ingot is the first group");
        assert_eq!(e.flags, NOTIFY_AND_HIGHLIGHT);
        assert_eq!(
            e.requirements,
            Some(vec![HolderSet::Items(vec![item("minecraft:raw_copper")])])
        );
        let RecipeDisplay::Furnace {
            ingredient,
            fuel,
            result,
            station,
            duration,
            experience,
        } = e.display
        else {
            panic!("a smelting recipe shows a furnace display");
        };
        assert_eq!(
            ingredient,
            SlotDisplay::Tag(HolderSet::Items(vec![item("minecraft:raw_copper")]))
        );
        assert_eq!(fuel, SlotDisplay::AnyFuel);
        assert_eq!(
            result,
            SlotDisplay::ItemStack(Stack::new(item("minecraft:copper_ingot"), 1))
        );
        assert_eq!(station, SlotDisplay::Item(item("minecraft:furnace")));
        assert_eq!(duration, 200);
        assert_eq!(experience, 0.7);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A recipe filter's `replace_input` (#5910) reaches the book swapped:
    /// the book writes from the network copy, so the swap must have run
    /// there, once, before the ingredient normalization. A world's pack
    /// carries the filter (the way the game reads them).
    #[test]
    fn a_recipe_filters_swapped_input_shows_swapped_in_the_book() {
        let root = resources(
            "filter_swap",
            &[(
                "copper_ingot_from_smelting_raw_copper",
                r#"{"type":"minecraft:smelting","cookingtime":200,"experience":0.7,
                    "ingredient":"minecraft:raw_copper",
                    "result":{"id":"minecraft:copper_ingot"}}"#,
            )],
        );
        let packs = vec![(
            "recipe_filter/minecraft:swap".to_owned(),
            vec![
                br#"{"filters":[{"id":"minecraft:copper_ingot_from_smelting_raw_copper",
                "replace_input":{"from":"minecraft:raw_copper","to":"minecraft:redstone"}}]}"#
                    .to_vec(),
            ],
        )];
        let overlay = horizon_world::loot::PackOverlay { files: &packs };
        let sync = SyncData::load(&root, &overlay).unwrap();
        let entries = sync.advancements.book_entries(
            "minecraft:copper_ingot_from_smelting_raw_copper",
            &sync,
            NOTIFY_AND_HIGHLIGHT,
        );
        assert_eq!(entries.len(), 1, "the recipe has one display");
        let mut r = Reader::new(&entries[0]);
        let e = RecipeBookEntry::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the entry ends with its flags");
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        assert_eq!(
            e.requirements,
            Some(vec![HolderSet::Items(vec![item("minecraft:redstone")])]),
            "the filter's swapped input, not the file's"
        );
        let RecipeDisplay::Furnace { ingredient, .. } = e.display else {
            panic!("a smelting recipe shows a furnace display");
        };
        assert_eq!(
            ingredient,
            SlotDisplay::Tag(HolderSet::Items(vec![item("minecraft:redstone")])),
            "the display shows the swapped input too"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn blasting_reaches_the_blast_furnace_book() {
        let root = resources(
            "blasting",
            &[(
                "redstone_from_blasting_redstone_ore",
                r#"{"type":"minecraft:blasting","category":"blocks","cookingtime":200,
                    "experience":0.7,"group":"redstone",
                    "ingredient":"minecraft:redstone_ore","result":{"id":"minecraft:redstone"}}"#,
            )],
        );
        let (sync, e) = entry(&root, "minecraft:redstone_from_blasting_redstone_ore");
        let item = |n: &str| sync.id("minecraft:item", n).unwrap();
        assert_eq!(e.id, 0);
        assert_eq!(
            e.category,
            sync.id(
                "minecraft:recipe_book_category",
                "minecraft:blast_furnace_blocks"
            )
            .unwrap()
        );
        let RecipeDisplay::Furnace {
            ingredient,
            station,
            duration,
            experience,
            ..
        } = e.display
        else {
            panic!("a blasting recipe shows a furnace display");
        };
        assert_eq!(
            ingredient,
            SlotDisplay::Tag(HolderSet::Items(vec![item("minecraft:redstone_ore")]))
        );
        assert_eq!(station, SlotDisplay::Item(item("minecraft:blast_furnace")));
        assert_eq!(duration, 200);
        assert_eq!(experience, 0.7);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `ServerRecipeBook.sendInitialRecipeBook`: the combined `recipe`
    /// packet, INIT, with the known recipes and the highlights — the bytes
    /// in vanilla's write order (state, settings, recipes, highlights).
    #[test]
    fn the_initial_book_lists_the_known_recipes_with_their_highlights() {
        let mut book = crate::recipe_book::Settings::default();
        book.recipes = ["minecraft:copper_ingot", "minecraft:torch"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        book.to_be_displayed = ["minecraft:torch".to_owned()].into_iter().collect();
        book.open = [true, false, true, false];
        book.filtering = [false, true, false, false];
        let bytes = ServerAdvancements::initial_recipe_book(&book);
        // Vanilla's write order, built by hand: the INIT state, the eight
        // settings booleans, the recipes, then the highlights.
        let mut w = Writer::new();
        w.varint(0);
        for (open, filtering) in [(true, false), (false, true), (true, false), (false, false)] {
            w.bool(open);
            w.bool(filtering);
        }
        w.varint(2);
        w.string("minecraft:copper_ingot");
        w.string("minecraft:torch");
        w.varint(1);
        w.string("minecraft:torch");
        assert_eq!(bytes, w.data, "the INIT packet's bytes");
        // And as the client reads it.
        let mut r = Reader::new(&bytes);
        let packet = Recipe::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the packet ends with its highlights");
        assert_eq!(packet.action, 0);
        assert_eq!(
            packet.settings.books,
            [(true, false), (false, true), (true, false), (false, false)]
        );
        assert_eq!(packet.keys, ["minecraft:copper_ingot", "minecraft:torch"]);
        assert_eq!(packet.highlights, ["minecraft:torch"]);
    }

    /// `ServerRecipeBook.addRecipes` sends ADD only when something was
    /// added, and `removeRecipes` sends REMOVE unconditionally — both with
    /// no highlights on the wire (`sendRecipes` passes an empty list).
    #[test]
    fn add_and_remove_send_the_combined_packet() {
        let book = crate::recipe_book::Settings::default();
        let added = ["minecraft:torch".to_owned()];
        let bytes = ServerAdvancements::recipe_book_add(&book, &added).unwrap();
        let mut r = Reader::new(&bytes);
        let packet = Recipe::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the ADD packet ends with its recipes");
        assert_eq!(packet.action, 1);
        assert_eq!(packet.keys, ["minecraft:torch"]);
        assert!(packet.highlights.is_empty(), "ADD carries no highlights");
        assert!(
            ServerAdvancements::recipe_book_add(&book, &[]).is_none(),
            "nothing added, nothing sent"
        );
        let bytes = ServerAdvancements::recipe_book_remove(&book, &added);
        let mut r = Reader::new(&bytes);
        let packet = Recipe::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the REMOVE packet ends with its recipes");
        assert_eq!(packet.action, 2);
        assert_eq!(packet.keys, ["minecraft:torch"]);
        let bytes = ServerAdvancements::recipe_book_remove(&book, &[]);
        let mut r = Reader::new(&bytes);
        let packet = Recipe::read(&mut r).unwrap();
        assert_eq!(packet.action, 2, "REMOVE is sent even when empty");
        assert!(packet.keys.is_empty());
    }

    /// A resources dir with the tick advancement that rewards a smelting
    /// recipe, and the recipe itself.
    fn tick_grant_resources(name: &str) -> PathBuf {
        let smelting = r#"{"type":"minecraft:smelting","cookingtime":200,"experience":0.7,
            "ingredient":"minecraft:raw_copper","result":{"id":"minecraft:copper_ingot"}}"#;
        let root = resources(name, &[("copper_ingot_from_smelting_raw_copper", smelting)]);
        let dir = root.join("data/minecraft/advancement");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("tick_grant.json"),
            r#"{"criteria":{"tick":{"trigger":"minecraft:tick"}},
            "rewards":{"recipes":["minecraft:copper_ingot_from_smelting_raw_copper"]}}"#,
        )
        .unwrap();
        root
    }

    /// The first tick's INIT carries the recipes the tick's advancements
    /// granted, highlighted — the book the client ends up with is the one
    /// vanilla's login INIT plus first-tick ADD leaves it with.
    #[test]
    fn the_first_tick_sends_the_initial_book_with_the_tick_grants() {
        let root = tick_grant_resources("first_tick_book");
        let sync = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        let mut progress = crate::advancements::Progress::default();
        let mut book = crate::recipe_book::Settings::default();
        let first = sync
            .advancements
            .first_tick(&sync, 0, &mut progress, &mut book);
        assert_eq!(first.granted.len(), 1, "the tick criterion was granted");
        let mut r = Reader::new(&first.recipe_book);
        let packet = Recipe::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the INIT packet ends with its highlights");
        assert_eq!(packet.action, 0, "INIT, not ADD");
        assert_eq!(
            packet.keys,
            ["minecraft:copper_ingot_from_smelting_raw_copper"]
        );
        assert_eq!(
            packet.highlights,
            ["minecraft:copper_ingot_from_smelting_raw_copper"],
            "the granted recipe is highlighted"
        );
        assert!(
            book.recipes
                .contains("minecraft:copper_ingot_from_smelting_raw_copper"),
            "the book knows the granted recipe"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A reload grants the tick advancement's recipes again as ADD, and a
    /// second reload — with nothing new to grant — sends nothing.
    #[test]
    fn a_reload_sends_the_newly_granted_recipes_as_add() {
        let root = tick_grant_resources("reload_book");
        let sync = SyncData::load(&root, &horizon_world::loot::PackOverlay::NONE).unwrap();
        let mut progress = crate::advancements::Progress::default();
        let mut book = crate::recipe_book::Settings::default();
        let mut granted = Vec::new();
        let bytes = sync
            .advancements
            .reload(0, &mut progress, &mut book, &mut granted)
            .expect("the reload grants the tick advancement");
        let mut r = Reader::new(&bytes);
        let packet = Recipe::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0, "the ADD packet ends with its recipes");
        assert_eq!(packet.action, 1, "ADD, not INIT");
        assert_eq!(
            packet.keys,
            ["minecraft:copper_ingot_from_smelting_raw_copper"]
        );
        assert!(packet.highlights.is_empty(), "ADD carries no highlights");
        assert!(
            sync.advancements
                .reload(0, &mut progress, &mut book, &mut granted)
                .is_none(),
            "a second reload grants nothing"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every recipe the game has, as a Horizon server sends it to a Horizon
    /// client: the client's own book keeps its entries, none is taken from the
    /// packet (a regression of parity with Horizon on both sides otherwise).
    /// Needs the prepared resources (`HORIZON_TEST_RESOURCES`, or the checkout's
    /// `.local`); passes without them.
    #[test]
    fn a_horizon_server_of_the_real_recipes_leaves_the_clients_book_as_it_is() {
        use crate::{
            crafting::Recipes,
            items::Items,
            recipe_book::{Book, PacketNames, RecipeIndex},
        };
        let root = std::env::var_os("HORIZON_TEST_RESOURCES")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.local/horizon-client")
                    .join(horizon_core::VANILLA_VERSION)
            });
        if !root.join("registries.json").exists() {
            return;
        }
        let none = &horizon_world::loot::PackOverlay::NONE;
        let sync = SyncData::load(&root, none).unwrap();
        let items = Items::catalog(&root, none).unwrap();
        let recipes = Recipes::load(&root, &items, none).unwrap();
        let mut book = Book::build(&recipes, &items);
        book.set_display_ids(&RecipeIndex::load(&root, none));
        let before: Vec<(String, i32, Option<String>)> = book
            .entries
            .iter()
            .map(|e| (e.id.clone(), e.display_id, e.group.clone()))
            .collect();
        let mut sent = Vec::new();
        for id in sync.advancements.recipes.keys() {
            for bytes in sync.advancements.book_entries(id, &sync, 0) {
                sent.push(RecipeBookEntry::read(&mut Reader::new(&bytes)).unwrap());
            }
        }
        assert!(sent.len() > 1000, "{} entries sent", sent.len());
        let item = |id: i32| {
            sync.builtin
                .get("minecraft:item")
                .and_then(|i| i.name(id))
                .map(str::to_owned)
        };
        let category = |id: i32| {
            sync.builtin
                .get("minecraft:recipe_book_category")
                .and_then(|i| i.name(id))
                .map(str::to_owned)
        };
        let tag = |name: &str| items.item_tag_order.get(name).cloned().unwrap_or_default();
        book.use_server_entries(
            &sent,
            &PacketNames {
                item: &item,
                category: &category,
                tag: &tag,
            },
        );
        let after: Vec<(String, i32, Option<String>)> = book
            .entries
            .iter()
            .map(|e| (e.id.clone(), e.display_id, e.group.clone()))
            .collect();
        let changed: Vec<_> = before
            .iter()
            .zip(&after)
            .filter(|(b, a)| b != a)
            .take(10)
            .collect();
        assert_eq!(after.len(), before.len(), "entries were added");
        assert!(changed.is_empty(), "entries changed: {changed:?}");
        assert!(book.server_requirements.is_empty());
    }
}
