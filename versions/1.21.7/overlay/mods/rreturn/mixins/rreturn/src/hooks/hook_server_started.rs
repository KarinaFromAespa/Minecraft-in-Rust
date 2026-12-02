use crate::game::Game;
use crate::mod_api;
// Bundle adaptation of the staged hook_server_started: phase 4 calls this only
// when the lifecycle phase is WorldOpenReady (the world is open:
// integrated_open finished, before the tick loop); there is no
// native_server_started function in 1.21.7. The bundle injects on
// native_world_lifecycle with priority 1, so this runs before the
// native-lifecycle injection at the same site, and gates on the phase here.
pub(crate) fn hook_server_started(game: &mut Game<'_>, phase: mod_api::WorldPhase) {
    if phase == mod_api::WorldPhase::WorldOpenReady {
        crate::game::autosave::rreturn::handle_server_started(game);
    }
}
