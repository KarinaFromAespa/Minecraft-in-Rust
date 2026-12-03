//! `SkeletonHorse` / `ZombieHorse.mobInteract` pass on an untamed horse, and
//! `Pig` / `Strider.mobInteract` take no second rider (1.21.1; item 70).
use crate::game::native_machines::tests::server_game;
use crate::game::*;
use horizon_client::items::ItemStack;
use horizon_client::mobs::{Mob, Species};
use horizon_client::motion::PlayerMotion;
use horizon_core::geometry::Vec3;

/// A server game with the player standing on open ground, not in creative.
fn game() -> Game<'static> {
    let mut game = server_game();
    game.options.dedicated = None;
    game.player = Some(PlayerMotion::new(game.motion, Vec3::new(4.5, 100.0, 4.5)).unwrap());
    game.level.player_uuid = Some([413, 0, 0, 1]);
    game.level.health = 20.0;
    game.creative = false;
    game
}

/// A mob of `kind` standing two blocks in front of the player.
fn mob(game: &mut Game<'_>, id: u32, kind: &str) -> usize {
    let ty = game
        .res
        .mob_types()
        .get(kind)
        .unwrap_or_else(|| panic!("{kind} in the prepared resources"))
        .clone();
    game.mobs
        .push(Mob::new(id, ty, Vec3::new(4.5, 100.0, 6.5), 0.0));
    game.mobs.len() - 1
}

fn target(id: u32) -> Option<InteractTarget> {
    Some(InteractTarget {
        id: id as i32,
        location: [0.0; 3],
    })
}

/// `ZombieHorse.mobInteract` (1.21.1): an untamed one passes before
/// `AbstractHorse.mobInteract`, so its red mushroom is neither eaten nor
/// taken — and a tamed one still eats it.
#[test]
#[ignore = "needs prepared resources"]
fn an_untamed_zombie_horse_passes_on_its_food() {
    let mut game = game();
    let index = mob(&mut game, 7, "minecraft:zombie_horse");
    *game.held_mut() = Some(ItemStack::new("minecraft:red_mushroom", 1));
    let health = game.mobs[index].health;
    assert!(
        !game.interact_mob(target(7)).unwrap(),
        "an untamed zombie horse passes"
    );
    assert_eq!(game.held().unwrap().count, 1, "the mushroom stays in hand");
    assert_eq!(game.mobs[index].extra.in_love, 0, "no love mode");
    assert_eq!(game.mobs[index].health, health, "not fed, not healed");
    // The gate is the taming, not the species: a tamed zombie horse eats.
    game.mobs[index].extra.tame = true;
    assert!(game.interact_mob(target(7)).unwrap(), "a tamed one eats");
    assert!(game.held().is_none(), "the mushroom is eaten");
    assert_eq!(game.mobs[index].extra.in_love, 600, "in love mode");
}

/// `SkeletonHorse.mobInteract` (1.21.1): an untamed one passes before
/// `AbstractHorse.mobInteract`, so wheat neither feeds it through the
/// mount path nor through `Animal.mobInteract`'s fall-through.
#[test]
#[ignore = "needs prepared resources"]
fn an_untamed_skeleton_horse_passes_on_horse_food() {
    let mut game = game();
    let index = mob(&mut game, 7, "minecraft:skeleton_horse");
    *game.held_mut() = Some(ItemStack::new("minecraft:wheat", 1));
    assert!(
        !game.interact_mob(target(7)).unwrap(),
        "an untamed skeleton horse passes"
    );
    assert_eq!(game.held().unwrap().count, 1, "the wheat stays in hand");
    assert_eq!(game.mobs[index].extra.in_love, 0, "no love mode");
}

/// `Strider.mobInteract` (1.21.1): the ride branch needs `!isVehicle`, so
/// a saddled strider that already carries someone takes no second rider —
/// and the same strider with no rider still boards.
#[test]
#[ignore = "needs prepared resources"]
fn a_strider_with_a_rider_takes_no_new_rider() {
    let mut game = game();
    let index = mob(&mut game, 7, "minecraft:strider");
    game.mobs[index].set_saddle(Some(ItemStack::new("minecraft:saddle", 1)));
    game.mobs[index].extra.rider = Some(999);
    assert!(
        !game.interact_mount(index, ""),
        "an occupied strider takes no second rider"
    );
    assert_eq!(game.riding, None, "the player stays on foot");
    // The gate is the rider, not the saddle: with no rider it boards.
    game.mobs[index].extra.rider = None;
    assert!(game.interact_mount(index, ""), "a free strider boards");
    assert_eq!(game.riding, Some(7), "the player rides the strider");
    assert_eq!(game.mobs[index].species(), Species::Strider);
}
