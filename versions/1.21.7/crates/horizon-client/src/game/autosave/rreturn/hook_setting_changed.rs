use crate::game::Game;
// Dead by design (phase 4): no `native_setting_changed` hook exists in
// 1.21.7; phase 6 already reloads settings from `native_settings_click`.
fn hook_setting_changed(game: &mut Game<'_>, mod_id: &str, key: &str) {
    let _ = key;
    if mod_id == crate::game::autosave::rreturn::MOD_ID {
        crate::game::autosave::rreturn::load_saved_settings(game);
    }
}
