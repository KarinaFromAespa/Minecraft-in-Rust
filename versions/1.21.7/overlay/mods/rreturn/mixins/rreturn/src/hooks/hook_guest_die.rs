use crate::game::Game;
use crate::game::lan::LanHost;
pub(crate) fn hook_guest_die(
    game: &Game<'_>,
    host: &mut LanHost,
    gi: usize,
    conn: u32,
) -> std::ops::ControlFlow<bool> {
    let _ = conn;
    match crate::game::autosave::rreturn::intercept_guest_die_in_host(
        game.world.game_time,
        host,
        gi,
    ) {
        std::ops::ControlFlow::Break(()) => std::ops::ControlFlow::Break(true),
        std::ops::ControlFlow::Continue(()) => std::ops::ControlFlow::Continue(()),
    }
}
