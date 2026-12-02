use crate::game::Game;
use horizon_client_input::keymapping::KeyAction;
// Bundle adaptation of the staged hook_key: native_key hands over `pressed`,
// not a KeyAction, and phase 4 builds the action at the call site. The bundle
// helper builds it here, so the injection binds the target's own parameters.
pub(crate) fn hook_key(game: &mut Game<'_>, key: &str, pressed: bool) {
    let action = if pressed {
        KeyAction::Press
    } else {
        KeyAction::Release
    };
    crate::game::autosave::rreturn::handle_key(game, key, action);
}
