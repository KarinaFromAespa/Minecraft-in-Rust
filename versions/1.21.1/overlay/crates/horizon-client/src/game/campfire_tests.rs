//! `CampfireBlock.useItemOn` in 1.21.1: a full campfire passes to the
//! default block interaction, so the held item's own use runs instead of the
//! use being consumed. 1.21.2 dropped `getCookableRecipe` for a property-set
//! test and answers CONSUME for a full campfire.
use super::*;
use horizon_client::{chunk::Chunk, containers::BlockEntity, items::ItemStack};
use horizon_core::position::ChunkPos;
use std::sync::Arc;

fn game() -> Game<'static> {
    let root = std::path::PathBuf::from(
        std::env::var_os("HORIZON_TEST_RESOURCES")
            .expect("set HORIZON_TEST_RESOURCES to prepared resources"),
    );
    let settings = Settings::default();
    let loaded = load_resources(
        root.clone(),
        None,
        &root,
        &settings,
        std::time::Instant::now(),
        false,
        true,
        &Progress::new(),
        &mut |_, _| unreachable!(),
    )
    .unwrap();
    let mut options = Options::parse(std::iter::empty()).unwrap().unwrap();
    options.resources = root.clone();
    options.execution_role = execution_role::ExecutionRole::IntegratedServer;
    let res: &'static _ = Box::leak(Box::new(loaded.resources));
    let mut game = Game::new(
        res,
        loaded.pack,
        loaded.gui.unwrap(),
        options,
        settings,
        Audio::silent(&root),
        None,
    )
    .unwrap();
    game.build_registries();
    game.set_allow_commands(true);
    game.world
        .chunks
        .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
    game.block_ticks
        .add_empty_chunk(ChunkPos::new(0, 0))
        .unwrap();
    for command in [
        "forceload add 0 0",
        "fill 0 99 0 15 99 15 stone",
        "tick freeze",
    ] {
        assert!(game.run_command(command), "{command}");
    }
    game
}

const AT: [i32; 3] = [8, 100, 8];

/// A campfire at `AT` with `filled` of its four slots holding raw beef.
fn campfire_with(game: &mut Game<'_>, filled: usize) {
    let state = game
        .pack
        .assets
        .registry
        .default_state("minecraft:campfire")
        .unwrap();
    game.world.set(AT[0], AT[1], AT[2], state).unwrap();
    let mut entity = BlockEntity::Campfire(Box::default());
    if let BlockEntity::Campfire(c) = &mut entity {
        for _ in 0..filled {
            let mut beef = ItemStack::new("minecraft:beef", 1);
            assert!(c.place_food(&mut beef, 600));
        }
    }
    game.world.block_entities.put((AT[0], AT[1], AT[2]), entity);
}

#[test]
#[ignore = "needs prepared resources in HORIZON_TEST_RESOURCES"]
fn a_full_campfire_passes_the_food_to_the_items_own_use() {
    let mut game = game();
    campfire_with(&mut game, 4);
    let beef = ItemStack::new("minecraft:beef", 5);
    assert!(
        game.recipes()
            .cook("minecraft:campfire_cooking", &beef)
            .is_some(),
        "the prepared resources carry the beef campfire recipe"
    );
    *game.held_mut() = Some(beef);
    // `getCookableRecipe` is empty when no slot is free, so `useItemOn`
    // passes to the default block interaction: `None`, and nothing is placed.
    assert_eq!(game.use_on_campfire(AT).unwrap(), None);
    assert_eq!(game.held().map(|s| s.count), Some(5));
}

#[test]
#[ignore = "needs prepared resources in HORIZON_TEST_RESOURCES"]
fn a_campfire_with_room_takes_one_of_the_held_food() {
    let mut game = game();
    campfire_with(&mut game, 3);
    let beef = ItemStack::new("minecraft:beef", 5);
    assert!(
        game.recipes()
            .cook("minecraft:campfire_cooking", &beef)
            .is_some(),
        "the prepared resources carry the beef campfire recipe"
    );
    *game.held_mut() = Some(beef);
    assert_eq!(game.use_on_campfire(AT).unwrap(), Some(true));
    assert_eq!(game.held().map(|s| s.count), Some(4), "one was placed");
    match game.world.block_entities.get(&(AT[0], AT[1], AT[2])) {
        Some(BlockEntity::Campfire(c)) => {
            assert_eq!(c.items[3].as_ref().map(|s| s.count), Some(1));
            assert_eq!(
                c.items[3].as_ref().map(|s| &*s.item),
                Some("minecraft:beef")
            );
            assert_eq!(c.total[3], 600, "the recipe's cooking time");
            assert_eq!(c.progress[3], 0);
        }
        other => panic!("a campfire entity, got {other:?}"),
    }
}

/// `CampfireBlockEntity.cookTick` (1.21.1): a finished slot drops the recipe's
/// assembled result, not the raw input (`assemble` through `quickCheck`,
/// `orElse` the input only when no recipe takes it any more).
#[test]
#[ignore = "needs prepared resources in HORIZON_TEST_RESOURCES"]
fn a_finished_item_drops_its_recipe_result() {
    let mut game = game();
    campfire_with(&mut game, 1);
    // The default campfire state is lit (`CampfireBlock`'s
    // `registerDefaultState`), so this tick is a `cookTick`, not a
    // `cooldownTick`.
    let state = game.world.block(AT[0], AT[1], AT[2]);
    assert_eq!(
        game.pack
            .assets
            .registry
            .state(state)
            .and_then(|s| s.properties.get("lit"))
            .map(String::as_str),
        Some("true"),
        "the campfire under test is lit"
    );
    // One tick short of done: the beef's time is 600.
    match game.world.block_entities.get_mut(&(AT[0], AT[1], AT[2])) {
        Some(BlockEntity::Campfire(c)) => c.progress[0] = 599,
        other => panic!("a campfire entity, got {other:?}"),
    }
    game.tick_campfire((AT[0], AT[1], AT[2])).unwrap();
    match game.world.block_entities.get(&(AT[0], AT[1], AT[2])) {
        Some(BlockEntity::Campfire(c)) => {
            assert!(c.items[0].is_none(), "the finished slot emptied")
        }
        other => panic!("a campfire entity, got {other:?}"),
    }
    assert_eq!(game.dropped.len(), 1, "one drop");
    assert_eq!(&*game.dropped[0].stack.item, "minecraft:cooked_beef");
    assert_eq!(game.dropped[0].stack.count, 1);
}

/// `cookTick`'s `orElse`: a finished slot no recipe takes any more drops the
/// item itself. (`placeFood` takes anything; the recipe check is `useItemOn`'s.)
#[test]
#[ignore = "needs prepared resources in HORIZON_TEST_RESOURCES"]
fn a_finished_item_without_a_recipe_drops_itself() {
    let mut game = game();
    campfire_with(&mut game, 0);
    match game.world.block_entities.get_mut(&(AT[0], AT[1], AT[2])) {
        Some(BlockEntity::Campfire(c)) => {
            let mut stick = ItemStack::new("minecraft:stick", 1);
            assert!(c.place_food(&mut stick, 5));
            c.progress[0] = 4;
        }
        other => panic!("a campfire entity, got {other:?}"),
    }
    game.tick_campfire((AT[0], AT[1], AT[2])).unwrap();
    match game.world.block_entities.get(&(AT[0], AT[1], AT[2])) {
        Some(BlockEntity::Campfire(c)) => {
            assert!(c.items[0].is_none(), "the finished slot emptied")
        }
        other => panic!("a campfire entity, got {other:?}"),
    }
    assert_eq!(game.dropped.len(), 1, "one drop");
    assert_eq!(&*game.dropped[0].stack.item, "minecraft:stick");
    assert_eq!(game.dropped[0].stack.count, 1);
}
