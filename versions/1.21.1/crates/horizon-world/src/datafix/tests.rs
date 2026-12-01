use super::*;
use crate::nbt::parse_snbt;

fn snbt(s: &str) -> Tag {
    parse_snbt(s).unwrap().0
}

#[test]
fn current_data_is_left_alone() {
    let mut tag = snbt("{DataVersion: 5023, Status: \"minecraft:full\"}");
    let before = tag.clone();
    update_chunk(&mut tag, "minecraft:overworld", Some("minecraft:noise"));
    assert_eq!(tag, before);
}

#[test]
fn saved_data_types_cover_both_layouts() {
    // 1.21.1's flat ids, and the 26.x namespaced forms kept as fallback.
    assert_eq!(saved_data_type("scoreboard.dat"), Some(Ty::SavedScoreboard));
    assert_eq!(
        saved_data_type("minecraft/scoreboard.dat"),
        Some(Ty::SavedScoreboard)
    );
    assert_eq!(saved_data_type("chunks.dat"), Some(Ty::SavedTickets));
    assert_eq!(
        saved_data_type("minecraft/chunk_tickets.dat"),
        Some(Ty::SavedTickets)
    );
    assert_eq!(saved_data_type("minecraft/raids.dat"), Some(Ty::SavedRaids));
    assert_eq!(saved_data_type("minecraft/ender_dragon_fight.dat"), None);
    // 1.21.1 has no world-border or stopwatch saved data (no DataFixTypes
    // entry), so those names map to nothing.
    assert_eq!(saved_data_type("minecraft/world_border.dat"), None);
    assert_eq!(saved_data_type("minecraft/stopwatches.dat"), None);
}

#[test]
fn item_stacks_of_1_20_take_components() {
    let mut player = snbt(
        "{DataVersion: 3465, Inventory: [{Slot: 0b, id: \"minecraft:diamond_sword\", Count: 1b, \
         tag: {Damage: 5, display: {Name: '{\"text\":\"Blade\"}'}}}]}",
    );
    update_player(&mut player);
    let stack = &dynamic::stream(player.get("Inventory"))[0];
    assert_eq!(
        dynamic::as_str(stack.get("id")).as_deref(),
        Some("minecraft:diamond_sword")
    );
    assert_eq!(stack.get("count"), Some(&Tag::Int(1)));
    let components = stack.get("components").expect("components");
    assert_eq!(components.get("minecraft:damage"), Some(&Tag::Int(5)));
    assert_eq!(
        components.get("minecraft:custom_name"),
        Some(&Tag::compound([("text", dynamic::string("Blade"))]))
    );
}

#[test]
fn level_data_of_1_20_moves_to_the_new_fields() {
    let mut level = snbt(
        "{DataVersion: 3465, Difficulty: 3b, DifficultyLocked: 1b, hardcore: 0b, SpawnX: 1, SpawnY: 64, SpawnZ: -3, \
         SpawnAngle: 90.0f, GameRules: {doFireTick: \"false\", keepInventory: \"true\", randomTickSpeed: \"5\"}}",
    );
    update(Ty::Level, &mut level, 3465, CURRENT);
    let settings = level
        .get("difficulty_settings")
        .expect("difficulty settings");
    assert_eq!(
        dynamic::as_str(settings.get("difficulty")).as_deref(),
        Some("hard")
    );
    assert_eq!(settings.get("locked"), Some(&Tag::Byte(1)));
    let rules = level.get("game_rules").expect("game rules");
    assert_eq!(rules.get("minecraft:keep_inventory"), Some(&Tag::Byte(1)));
    assert_eq!(rules.get("minecraft:random_tick_speed"), Some(&Tag::Int(5)));
    assert_eq!(
        rules.get("minecraft:fire_spread_radius_around_player"),
        Some(&Tag::Int(0))
    );
    assert_eq!(
        level.get("spawn").and_then(|s| s.get("pos")),
        Some(&Tag::IntArray(vec![1, 64, -3]))
    );
}

#[test]
fn block_states_take_their_new_field_names() {
    let mut chunk = snbt(
        "{DataVersion: 4903, Status: \"minecraft:full\", sections: [{Y: 0b, block_states: \
         {palette: [{Name: \"minecraft:chain\", Properties: {axis: \"y\"}}]}}]}",
    );
    update_chunk(&mut chunk, "minecraft:the_nether", Some("minecraft:noise"));
    let section = &dynamic::stream(chunk.get("sections"))[0];
    let state = &dynamic::stream(section.get("block_states").and_then(|b| b.get("palette")))[0];
    assert_eq!(
        dynamic::as_str(state.get("id")).as_deref(),
        Some("minecraft:chain")
    );
    assert!(state.get("properties").is_some());
    assert_eq!(chunk.get("DataVersion"), Some(&Tag::Int(CURRENT)));
}

#[test]
fn block_states_from_the_flattening_on_are_not_renamed() {
    if !tables::available() {
        eprintln!("skipping: no prepared datafix tables");
        return;
    }
    let props = [("facing".to_owned(), "north".to_owned())];
    assert_eq!(
        native_upgrade_block_state("minecraft:oak_stairs", &props, FLATTENING),
        ("minecraft:oak_stairs".to_owned(), props.to_vec())
    );
    assert_eq!(
        native_upgrade_block_state("minecraft:no_such_block", &[], 1400),
        ("minecraft:no_such_block".to_owned(), Vec::new())
    );
}

#[test]
fn block_states_from_before_the_flattening_take_their_new_names() {
    if !tables::available() {
        eprintln!("skipping: no prepared datafix tables");
        return;
    }
    let granite = [("variant".to_owned(), "granite".to_owned())];
    assert_eq!(
        native_upgrade_block_state("minecraft:stone", &granite, 1400),
        ("minecraft:granite".to_owned(), Vec::new())
    );
    // The same state written after the flattening is not upgraded.
    assert_eq!(
        native_upgrade_block_state("minecraft:stone", &granite, FLATTENING),
        ("minecraft:stone".to_owned(), granite.to_vec())
    );
}

#[test]
fn boats_take_the_generic_entity_id() {
    // 1.21.1's V705 maps every boat to the generic boat entity; the
    // per-wood boat split is 1.21.2's.
    for (item, entity) in [
        ("minecraft:boat", "minecraft:boat"),
        ("minecraft:oak_boat", "minecraft:boat"),
        ("minecraft:dark_oak_chest_boat", "minecraft:chest_boat"),
        ("minecraft:bamboo_raft", "minecraft:boat"),
        ("minecraft:bamboo_chest_raft", "minecraft:chest_boat"),
    ] {
        let mut stack = snbt(&format!(
            "{{id: \"{item}\", Count: 1b, tag: {{EntityTag: {{}}}}}}"
        ));
        super::items::add_names(&mut stack);
        let entity_tag = stack
            .get("tag")
            .and_then(|t| t.get("EntityTag"))
            .expect("EntityTag");
        assert_eq!(
            dynamic::as_str(entity_tag.get("id")).as_deref(),
            Some(entity),
            "{item} should name {entity}"
        );
    }
}
