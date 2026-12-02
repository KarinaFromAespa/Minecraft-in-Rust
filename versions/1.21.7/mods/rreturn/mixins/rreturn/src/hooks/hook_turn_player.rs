use crate::game::Game;
// Bundle adaptation of the staged hook_turn_player: phase 4 calls this after
// turn_player's studio-freecam early return, so the freecam keeps turning
// while scrubbing blocks the player. The bundle injects at HEAD, so the gate
// lives here: a freecam turn is not the player turning.
pub(crate) fn hook_turn_player(
    game: &mut Game<'_>,
    xo: f64,
    yo: f64,
) -> std::ops::ControlFlow<()> {
    let _ = (xo, yo);
    if game.studio_freecam.active {
        return std::ops::ControlFlow::Continue(());
    }
    if crate::game::autosave::rreturn::is_scrubbing() {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
