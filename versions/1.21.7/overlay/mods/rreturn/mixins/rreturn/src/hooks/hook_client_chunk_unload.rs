use crate::game::Game;
// Bundle rewrite of the staged hook_client_chunk_unload: phase 4 loops over
// update_world's unloaded chunks behind a remote gate, after
// native_chunks_changed (which returns early on a remote client, so without
// this the scrub ring never hears of a client chunk dropping). The bundle
// injects AFTER_CALL on update_world (selector self.native_chunks_changed),
// so the loop and the gate live here; the per-chunk call is phase 4's.
pub(crate) fn hook_client_chunk_unload(
    game: &mut Game<'_>,
    unloaded: &[std::sync::Arc<horizon_client::chunk::Chunk>],
) {
    if game.remote.is_some() {
        for chunk in unloaded {
            crate::game::autosave::rreturn::handle_client_chunk_unload(
                game,
                game.dim.id(),
                [chunk.x, chunk.z],
            );
        }
    }
}
