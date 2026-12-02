use crate::game::Game;
use horizon_client_input::keymapping::KeyAction;
pub(crate) fn hook_key(game: &mut Game<'_>, key: &str, action: KeyAction) {
    crate::game::autosave::rreturn::handle_key(game, key, action);
}
