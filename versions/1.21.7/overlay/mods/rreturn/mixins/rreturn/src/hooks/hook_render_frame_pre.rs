use crate::game::Game;
pub(crate) fn hook_render_frame_pre(game: &mut Game<'_>) {
    // The 26.3 partials are unused: `on_frame_render_pre` takes them underscored.
    crate::game::autosave::rreturn::handle_frame_render_pre(game, 0.0, 0.0);
}
