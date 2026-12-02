use crate::game::Game;
// Bundle adaptation of the staged hook_render_gui_post: phase 4 gates on the
// last layer of the in-game HUD pass (tab_list) at the call site, so the scrub
// HUD draws over vanilla HUD without hiding any layer. The bundle helper takes
// the layer and gates here.
pub(crate) fn hook_render_gui_post(
    game: &Game<'_>,
    layer: &str,
    draw: &mut horizon_client::hud::HudBatch,
) {
    if layer == "minecraft:tab_list" {
        crate::game::autosave::rreturn::handle_render_gui_post(game, draw);
    }
}
