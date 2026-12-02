use crate::game::Game;
// Bundle-only helper for phase 6's settings-click glue: RReturn's settings
// page writes through Host::set_setting, so the runtime state is reloaded
// after the click. It runs as RETURN on native_settings_click, so the trait
// dispatch has already written the clicked value. There is no
// native_setting_changed hook in 1.21.7 (see hook_setting_changed, dead by
// design); this is its replacement.
pub(crate) fn hook_settings_click(game: &Game<'_>, mod_id: &str) {
    if mod_id == crate::game::autosave::rreturn::MOD_ID {
        crate::game::autosave::rreturn::load_saved_settings(game);
    }
}
