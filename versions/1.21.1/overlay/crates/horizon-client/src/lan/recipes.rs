//! ClientboundUpdateRecipesPacket: 1.21.1's whole recipe list, each holder
//! its id and its serializer's network form, read from the data pack's
//! recipe files.
use super::data::SyncData;
use horizon_protocol::buf::Writer;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::{Arc, Mutex},
};

/// An ingredient as its HolderSet: a tag, or the items listed.
enum Ingredient {
    Tag(String),
    Items(Vec<String>),
}

fn ingredient(v: &Value) -> Option<Ingredient> {
    match v {
        Value::String(s) => Some(match s.strip_prefix('#') {
            Some(tag) => Ingredient::Tag(tag.to_owned()),
            None => Ingredient::Items(vec![s.clone()]),
        }),
        Value::Array(a) => Some(Ingredient::Items(
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect(),
        )),
        // A brewing slot: the item predicate's `item` ingredient.
        Value::Object(o) => ingredient(o.get("item")?),
        _ => None,
    }
}

/// Every recipe file, by recipe id (the registry's order): read through
/// `json_folder`, so a load holding the folder shares one read of it. A file
/// that can't be read or doesn't parse is left out.
fn recipes(dir: &Path, namespace: &str, out: &mut BTreeMap<String, Value>) {
    let Ok(folder) = horizon_world::json_folder::read(dir) else {
        return;
    };
    for file in &folder.files {
        if let Ok(v) = serde_json::from_slice(file.bytes().unwrap_or_default()) {
            out.insert(format!("{namespace}:{}", file.name), v);
        }
    }
}

/// Horizon's optional recipe viewer transfer. An empty clientbound payload
/// advertises support. Requests carry a menu id and resource location.
pub const TRANSFER_CHANNEL: &str = "horizon:recipe_transfer";

/// The recipes by id in vanilla's registration order (path, then namespace),
/// the order `RecipeManager` numbers groups and lists the stonecutter's
/// recipes in, and so the order the host's own tables keep.
fn registration_order<V>(all: &BTreeMap<String, V>) -> Vec<&V> {
    let mut ordered: Vec<_> = all.iter().collect();
    ordered.sort_by_cached_key(|(id, _)| horizon_client::crafting::registration_key(id));
    ordered.into_iter().map(|(_, v)| v).collect()
}

/// The packs' recipe files over the game's own: the top pack's file for
/// each id (`SimpleJsonResourceReloadListener`).
pub(super) fn overlay_recipes(
    overlay: &horizon_world::loot::PackOverlay,
    out: &mut BTreeMap<String, Value>,
) {
    for (id, files) in overlay.kind("recipe") {
        if let Ok(v) = serde_json::from_slice::<Value>(horizon_world::loot::PackOverlay::top(files))
        {
            out.insert(id.to_owned(), v);
        }
    }
}

/// The network copy's recipes: every recipe file and overlay recipe, each
/// ingredient object — NeoForge's shapes, a brewing slot's item predicate —
/// replaced by the flat item list the crafting copy resolves it to. The
/// crafting copy resolves these shapes where it loads them; this copy reads
/// the files again, and `holder_set` writes any object it meets as an empty
/// list. A recipe that keeps an object the loader cannot parse (a mod's own
/// ingredient kind) is left out: the server does not load it, and an empty
/// ingredient in its place misleads the client.
pub(super) fn network_recipes(
    resources: &Path,
    overlay: &horizon_world::loot::PackOverlay,
) -> (BTreeMap<String, Box<str>>, HashMap<String, i32>) {
    let mut all = BTreeMap::new();
    recipes(
        &resources.join("data/minecraft/recipe"),
        "minecraft",
        &mut all,
    );
    for namespace in horizon_items::content_namespaces::namespaces(resources) {
        if namespace != "minecraft" {
            recipes(
                &resources.join(format!("data/{namespace}/recipe")),
                &namespace,
                &mut all,
            );
        }
    }
    overlay_recipes(overlay, &mut all);
    // The data's recipe filters, as the server's own tables apply them
    // (#5910), once, before the ingredient normalization, so a swapped
    // name resolves and every copy — the book's displays, the property
    // sets — agrees on the swapped recipe.
    let filters = horizon_items::recipe_filters::RecipeFilters::load(resources, overlay);
    all.retain(|id, r| filters.apply(id, r));
    match horizon_client::items::Items::catalog(resources, overlay) {
        Ok(items) => all.retain(|_, r| normalize_ingredients(r, &items)),
        Err(e) => log::warn!("recipes: NeoForge's ingredient shapes stay unresolved: {e}"),
    }
    // RecipeManager.unpackRecipeInfo's group numbers, while the files are
    // still parsed.
    let mut groups = HashMap::new();
    for r in registration_order(&all) {
        if let Some(g) = r["group"].as_str().filter(|g| !g.is_empty()) {
            let next = groups.len() as i32;
            groups.entry(g.to_owned()).or_insert(next);
        }
    }
    // Each file as its compact JSON text: a book entry parses the one it
    // needs, and the parsed files would keep about 5 MB alive for the
    // server's whole run.
    let all = all
        .into_iter()
        .map(|(id, r)| (id, r.to_string().into_boxed_str()))
        .collect();
    (all, groups)
}

/// An ingredient object's flat item list: the shape NeoForge's standard
/// kinds resolve to, or a brewing predicate's `item`. `None`: the object is
/// a kind the loader does not know, a mod's own.
fn flat(ing: &Value, items: &horizon_client::items::Items) -> Option<Value> {
    if !ing.is_object() {
        return None;
    }
    let parsed = horizon_client::crafting::Ingredient::parse(ing, items).or_else(|| {
        // A brewing slot's item predicate: its `ingredient` field.
        ing.get("item")
            .and_then(|v| horizon_client::crafting::Ingredient::parse(v, items))
    })?;
    Some(Value::Array(
        parsed
            .order
            .iter()
            .map(|i| Value::String(i.clone()))
            .collect(),
    ))
}

/// Replace each of a recipe's ingredient objects with its flat item list,
/// so `holder_set` writes the items instead of an empty list. `false`: the
/// recipe keeps an object the loader cannot parse.
fn normalize_ingredients(r: &mut Value, items: &horizon_client::items::Items) -> bool {
    let known = r["type"]
        .as_str()
        .is_some_and(|t| t.starts_with("minecraft:"));
    if !known {
        return true;
    }
    let mut parsed = true;
    // The shaped recipe's key: a map of symbols to ingredients.
    if let Some(map) = r.get_mut("key").and_then(|k| k.as_object_mut()) {
        for ing in map.values_mut() {
            if let Some(replacement) = flat(ing, items) {
                *ing = replacement;
            } else if ing.is_object() {
                parsed = false;
            }
        }
    }
    // The list and single-ingredient keys, the smithing trio, the brewing
    // pair.
    for key in [
        "ingredients",
        "ingredient",
        "base",
        "addition",
        "template",
        "input",
        "reagent",
    ] {
        let Some(ing) = r.get_mut(key) else { continue };
        if let Some(replacement) = flat(ing, items) {
            *ing = replacement;
            continue;
        }
        if let Value::Array(a) = ing {
            for entry in a.iter_mut() {
                if let Some(replacement) = flat(entry, items) {
                    *entry = replacement;
                } else if entry.is_object() {
                    parsed = false;
                }
            }
        } else if ing.is_object() {
            parsed = false;
        }
    }
    parsed
}

/// The packet's payload for the network copy's recipes (`network_recipes`).
pub fn update_recipes(all: &BTreeMap<String, Box<str>>, sync: &SyncData) -> Vec<u8> {
    // The 1.21.1 `minecraft:recipe_serializer` registry, in registration
    // order: a holder carries its serializer's id, then its fields
    // (`RecipeHolder.STREAM_CODEC`: the id, then `Recipe.STREAM_CODEC`).
    const SERIALIZERS: &[&str] = &[
        "minecraft:crafting_shaped",
        "minecraft:crafting_shapeless",
        "minecraft:crafting_special_armordye",
        "minecraft:crafting_special_bookcloning",
        "minecraft:crafting_special_mapcloning",
        "minecraft:crafting_special_mapextending",
        "minecraft:crafting_special_firework_rocket",
        "minecraft:crafting_special_firework_star",
        "minecraft:crafting_special_firework_star_fade",
        "minecraft:crafting_special_tippedarrow",
        "minecraft:crafting_special_bannerduplicate",
        "minecraft:crafting_special_shielddecoration",
        "minecraft:crafting_special_shulkerboxcoloring",
        "minecraft:crafting_special_suspiciousstew",
        "minecraft:crafting_special_repairitem",
        "minecraft:smelting",
        "minecraft:blasting",
        "minecraft:smoking",
        "minecraft:campfire_cooking",
        "minecraft:stonecutting",
        "minecraft:smithing_transform",
        "minecraft:smithing_trim",
        "minecraft:crafting_decorated_pot",
    ];
    let tags: BTreeMap<&str, &[i32]> = sync
        .tags
        .registries
        .iter()
        .filter(|r| r.registry == "minecraft:item")
        .flat_map(|r| r.tags.iter())
        .map(|t| (t.name.trim_start_matches("minecraft:"), t.ids.as_slice()))
        .collect();
    // An item the registries do not know is left out, not sent as id 0.
    let item = |name: &str| sync.id("minecraft:item", name);
    let items = |i: &Ingredient| -> Vec<i32> {
        match i {
            Ingredient::Tag(t) => tags
                .get(t.trim_start_matches("minecraft:"))
                .map(|ids| ids.to_vec())
                .unwrap_or_default(),
            Ingredient::Items(list) => list.iter().filter_map(|n| item(n)).collect(),
        }
    };
    // A normalized ingredient value's items: a tag expands, a list keeps its
    // order. An ingredient no loader knows is empty: the server does not
    // load it, and an empty slot in its place would mislead the client.
    let items_of = |v: &Value| -> Vec<i32> {
        match ingredient(v) {
            Some(i) => items(&i),
            None => Vec::new(),
        }
    };
    // A recipe's result as (item, count): `None` when the result's item is
    // not in the synced registries, or its count is not positive.
    let result = |r: &Value| -> Option<(i32, i32)> {
        let id = item(horizon_world::loot::recipe_result_id(&r["result"])?)?;
        let count = r["result"]["count"].as_i64().unwrap_or(1);
        (count >= 1).then_some((id, count as i32))
    };
    // `CraftingBookCategory` by its serialized name: building, redstone,
    // equipment, misc (the default).
    let crafting_category = |r: &Value| -> i32 {
        match r["category"].as_str().unwrap_or("misc") {
            "building" => 0,
            "redstone" => 1,
            "equipment" => 2,
            _ => 3,
        }
    };
    // `CookingBookCategory`: food, blocks, misc (the default).
    let cooking_category = |r: &Value| -> i32 {
        match r["category"].as_str().unwrap_or("misc") {
            "food" => 0,
            "blocks" => 1,
            _ => 2,
        }
    };
    fn group(r: &Value) -> &str {
        r["group"].as_str().unwrap_or("")
    }
    // `ItemStack.STREAM_CODEC` for a stack with no components: its count,
    // its item, no added components and none removed. A result with
    // components is not written: the network copy carries none.
    fn write_stack(w: &mut Writer, item: i32, count: i32) {
        w.varint(count);
        w.varint(item);
        w.varint(0);
        w.varint(0);
    }
    // `Ingredient.CONTENTS_STREAM_CODEC`: the stacks, one count-1 stack
    // each.
    fn write_ingredient(w: &mut Writer, ids: &[i32]) {
        w.varint(ids.len() as i32);
        for &id in ids {
            write_stack(w, id, 1);
        }
    }
    // One holder's bytes: `None` when the recipe cannot be written in
    // 1.21.1's form — a mod's serializer has no id Rust can write, or a
    // field vanilla's loader would reject (a missing pattern, an empty
    // required ingredient, an unknown result) is absent.
    let encode = |id: &str, r: &Value| -> Option<Vec<u8>> {
        let ty = r["type"].as_str()?;
        let serializer = SERIALIZERS.iter().position(|s| *s == ty)?;
        let mut w = Writer::new();
        w.string(id);
        w.varint(serializer as i32);
        match serializer {
            0 => {
                // ShapedRecipePattern: width, height, then the row-major
                // cells, a space for an empty cell.
                let pattern = r["pattern"].as_array()?;
                let height = pattern.len();
                let width = pattern.first()?.as_str()?.chars().count();
                if !(1..=3).contains(&width) || !(1..=3).contains(&height) {
                    return None;
                }
                let key = r["key"].as_object()?;
                w.string(group(r));
                w.varint(crafting_category(r));
                w.varint(width as i32);
                w.varint(height as i32);
                for row in pattern {
                    let row = row.as_str()?;
                    if row.chars().count() != width {
                        return None;
                    }
                    for c in row.chars() {
                        if c == ' ' {
                            write_ingredient(&mut w, &[]);
                        } else {
                            write_ingredient(&mut w, &items_of(key.get(&c.to_string())?));
                        }
                    }
                }
                let (item, count) = result(r)?;
                write_stack(&mut w, item, count);
                w.bool(r["show_notification"].as_bool().unwrap_or(true));
            }
            1 => {
                let ingredients = r["ingredients"].as_array()?;
                if ingredients.is_empty() || ingredients.len() > 9 {
                    return None;
                }
                w.string(group(r));
                w.varint(crafting_category(r));
                w.varint(ingredients.len() as i32);
                for ing in ingredients {
                    let ids = items_of(ing);
                    if ids.is_empty() {
                        return None;
                    }
                    write_ingredient(&mut w, &ids);
                }
                let (item, count) = result(r)?;
                write_stack(&mut w, item, count);
            }
            2..=14 | 22 => {
                // A special recipe (and the decorated pot): only its book
                // category.
                w.varint(crafting_category(r));
            }
            15..=18 => {
                // SimpleCookingSerializer: group, category, ingredient,
                // result, experience, cooking time. The time's default is
                // the serializer's own: 200 for smelting, 100 otherwise.
                let ids = items_of(&r["ingredient"]);
                if ids.is_empty() {
                    return None;
                }
                w.string(group(r));
                w.varint(cooking_category(r));
                write_ingredient(&mut w, &ids);
                let (item, count) = result(r)?;
                write_stack(&mut w, item, count);
                w.f32(r["experience"].as_f64().unwrap_or(0.0) as f32);
                let default = if serializer == 15 { 200 } else { 100 };
                w.varint(r["cookingtime"].as_i64().unwrap_or(default) as i32);
            }
            19 => {
                // SingleItemRecipe: group, ingredient, result.
                let ids = items_of(&r["ingredient"]);
                if ids.is_empty() {
                    return None;
                }
                w.string(group(r));
                write_ingredient(&mut w, &ids);
                let (item, count) = result(r)?;
                write_stack(&mut w, item, count);
            }
            20 => {
                // SmithingTransformRecipe: template, base, addition, result.
                write_ingredient(&mut w, &items_of(&r["template"]));
                write_ingredient(&mut w, &items_of(&r["base"]));
                write_ingredient(&mut w, &items_of(&r["addition"]));
                let (item, count) = result(r)?;
                write_stack(&mut w, item, count);
            }
            21 => {
                // SmithingTrimRecipe: template, base, addition, no result.
                write_ingredient(&mut w, &items_of(&r["template"]));
                write_ingredient(&mut w, &items_of(&r["base"]));
                write_ingredient(&mut w, &items_of(&r["addition"]));
            }
            _ => return None,
        }
        Some(w.data)
    };
    // The recipes by id in vanilla's registration order (path, then
    // namespace), the order `RecipeManager` numbers groups and lists the
    // stonecutter's recipes in.
    let mut ordered: Vec<(&str, Value)> = all
        .iter()
        .filter_map(|(id, text)| {
            serde_json::from_str::<Value>(text)
                .ok()
                .map(|v| (id.as_str(), v))
        })
        .collect();
    ordered.sort_by_cached_key(|(id, _)| horizon_client::crafting::registration_key(id));
    let mut holders: Vec<Vec<u8>> = Vec::new();
    for (id, r) in &ordered {
        if let Some(bytes) = encode(id, r) {
            holders.push(bytes);
        }
    }
    let mut w = Writer::new();
    w.varint(holders.len() as i32);
    for bytes in holders {
        w.bytes(&bytes);
    }
    w.data
}

/// The Horizon channel a server sends its clients the recipes its native mods
/// asked for (`native_datapack_sync`), NeoForge's
/// `OnDatapackSyncEvent.sendRecipes`. Horizon clients only.
pub const CONTENT_CHANNEL: &str = "horizon:recipe_content";
/// `ClientboundCustomPayloadPacket`'s cap on a payload, less room for the
/// envelope.
const CONTENT_MAX: usize = 1_048_576 - 1024;

/// One payload of the recipe content: some recipes as `(id, json)`, and on the
/// last one the recipe types they replace on the client (a type the server has
/// no recipe of still empties the client's).
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ContentPart {
    pub recipes: Vec<(String, Value)>,
    pub last: Option<Vec<String>>,
}

/// The payloads for `types`' recipes among `sources` (`Recipes::sources`,
/// vanilla's ids bare), ids made whole (`minecraft:<name>`). With no type
/// asked for: nothing, or with `reset` (this server sent recipes before) one
/// last part with no types, which puts its clients back on their own. A
/// recipe too big for a payload of its own is left out.
pub fn encode_content(types: &[String], sources: &[(String, Value)], reset: bool) -> Vec<Vec<u8>> {
    // The last part carries the types: they count against its cap too.
    let types_len = serde_json::to_string(types).map_or(0, |t| t.len()) + 32;
    if types_len > CONTENT_MAX {
        log::warn!("Horizon: too many recipe types to send to clients");
        return Vec::new();
    }
    if types.is_empty() && !reset {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut part: Vec<(String, Value)> = Vec::new();
    let mut size = 0;
    for (name, v) in sources {
        if !types.iter().any(|t| v["type"].as_str() == Some(t)) {
            continue;
        }
        let id = if name.contains(':') {
            name.clone()
        } else {
            format!("minecraft:{name}")
        };
        let len = id.len() + v.to_string().len() + 8;
        if len > CONTENT_MAX {
            log::warn!("Horizon: recipe {id} is too big to send to clients");
            continue;
        }
        if size + len > CONTENT_MAX {
            let recipes = std::mem::take(&mut part);
            out.push(
                serde_json::to_vec(&ContentPart {
                    recipes,
                    last: None,
                })
                .unwrap_or_default(),
            );
            size = 0;
        }
        size += len;
        part.push((id, v.clone()));
    }
    if size + types_len > CONTENT_MAX {
        let recipes = std::mem::take(&mut part);
        out.push(
            serde_json::to_vec(&ContentPart {
                recipes,
                last: None,
            })
            .unwrap_or_default(),
        );
    }
    let last = ContentPart {
        recipes: part,
        last: Some(types.to_vec()),
    };
    out.push(serde_json::to_vec(&last).unwrap_or_default());
    out
}

/// What the server sends its Horizon clients now (`set_content`).
static CONTENT: Mutex<Option<Arc<Vec<Vec<u8>>>>> = Mutex::new(None);

/// The recipe content the server sends from now on, at a join and after a
/// `/reload` (one server per process, as `lan::sync_data`).
pub fn set_content(payloads: Vec<Vec<u8>>) {
    if !payloads.is_empty() {
        SENT.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    *CONTENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(payloads));
}

/// Whether this server sent its clients recipes before: a later load that
/// asks for none must put them back on their own (`encode_content`'s reset).
static SENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn sent_before() -> bool {
    SENT.load(std::sync::atomic::Ordering::Relaxed)
}

/// The payloads to send a Horizon client; none when no mod asked.
pub fn content() -> Arc<Vec<Vec<u8>>> {
    CONTENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

#[cfg(test)]
mod content_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn content_keeps_the_asked_types_and_ends_with_them() {
        let sources = vec![
            ("furnace".to_owned(), json!({"type": "minecraft:smelting"})),
            (
                "stick".to_owned(),
                json!({"type": "minecraft:crafting_shaped"}),
            ),
            ("mymod:crush".to_owned(), json!({"type": "mymod:crusher"})),
        ];
        assert!(encode_content(&[], &sources, false).is_empty());
        // After a sync that sent recipes, asking for none sends an empty last part.
        let reset = encode_content(&[], &sources, true);
        assert_eq!(reset.len(), 1);
        let part: ContentPart = serde_json::from_slice(&reset[0]).unwrap();
        assert!(part.recipes.is_empty());
        assert_eq!(part.last.as_deref(), Some(&[][..]));
        let types = vec![
            "minecraft:smelting".to_owned(),
            "mymod:crusher".to_owned(),
            "x:none".to_owned(),
        ];
        let parts = encode_content(&types, &sources, false);
        assert_eq!(parts.len(), 1);
        let part: ContentPart = serde_json::from_slice(&parts[0]).unwrap();
        let ids: Vec<&str> = part.recipes.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["minecraft:furnace", "mymod:crush"]);
        assert_eq!(part.last.as_deref(), Some(types.as_slice()));
    }

    #[test]
    fn content_splits_under_the_payload_cap() {
        let big = "x".repeat(300_000);
        let sources: Vec<_> = (0..10)
            .map(|i| (format!("m:r{i}"), json!({"type": "m:t", "pad": big})))
            .collect();
        let parts = encode_content(&["m:t".to_owned()], &sources, false);
        assert!(parts.len() >= 3);
        let mut n = 0;
        for (i, p) in parts.iter().enumerate() {
            assert!(p.len() <= 1_048_576);
            let part: ContentPart = serde_json::from_slice(p).unwrap();
            assert_eq!(part.last.is_some(), i + 1 == parts.len());
            n += part.recipes.len();
        }
        assert_eq!(n, 10);
    }

    #[test]
    fn a_long_type_list_keeps_the_last_part_under_the_cap() {
        let types: Vec<String> = (0..5000)
            .map(|i| format!("mod{i}:type_with_a_long_name"))
            .collect();
        let big = "x".repeat(1_000_000);
        let sources = vec![(
            "m:r".to_owned(),
            json!({"type": "mod0:type_with_a_long_name", "pad": big}),
        )];
        let parts = encode_content(&types, &sources, false);
        assert_eq!(parts.len(), 2);
        assert!(parts.iter().all(|p| p.len() <= 1_048_576));
        let last: ContentPart = serde_json::from_slice(&parts[1]).unwrap();
        assert!(last.recipes.is_empty());
        assert_eq!(last.last.map(|t| t.len()), Some(5000));
    }
}
