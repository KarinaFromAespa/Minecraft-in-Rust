use crate::game::Game;
// Bundle rewrite of the staged hook_movement_input: the staged helper returns
// ControlFlow<Keys> and the call site zeroes the out-parameters on Break. A
// cancellable HEAD Break would skip native_movement_input's trait dispatch
// instead of zeroing them, so this form takes the four out-parameters and
// zeroes them itself. It runs as RETURN, so the trait dispatch runs first,
// exactly as in phase 4.
pub(crate) fn hook_movement_input(
    game: &Game<'_>,
    forward: &mut f32,
    strafe: &mut f32,
    jump: &mut bool,
    sneak: &mut bool,
) {
    let _ = game;
    if crate::game::autosave::rreturn::is_scrubbing() {
        *forward = 0.0;
        *strafe = 0.0;
        *jump = false;
        *sneak = false;
    }
}
