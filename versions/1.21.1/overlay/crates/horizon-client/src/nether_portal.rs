//! `PortalProcessor` and an entity's portal cooldown
//! (`Entity.setAsInsidePortal` / `handlePortal`) for nether portals.
use horizon_core::position::BlockPos;

/// `Entity.getDimensionChangingDelay`: the portal cooldown of an entity that
/// went through a portal.
pub const ENTITY_DELAY: i32 = 300;

/// `PortalProcessor` for a nether portal.
#[derive(Clone, Copy, Debug)]
pub struct Process {
    pub entry: BlockPos,
    pub time: i32,
    pub inside: bool,
}
impl Process {
    /// `processPortalTeleportation`: whether the entity goes through now.
    pub fn process(&mut self, allowed: bool, transition_time: i32) -> bool {
        if !self.inside {
            // decayTick
            self.time = (self.time - 4).max(0);
            return false;
        }
        self.inside = false;
        if !allowed {
            return false;
        }
        let time = self.time;
        self.time += 1;
        time >= transition_time
    }
}

/// An entity's `portalCooldown` and `portalProcess`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PortalState {
    pub cooldown: i32,
    pub process: Option<Process>,
}
impl PortalState {
    /// `Entity.setAsInsidePortal` for a nether portal block at `pos`.
    pub fn set_inside(&mut self, pos: BlockPos, delay: i32) {
        if self.cooldown > 0 {
            self.cooldown = delay;
            return;
        }
        match &mut self.process {
            None => {
                self.process = Some(Process {
                    entry: pos,
                    time: 0,
                    inside: true,
                })
            }
            Some(p) if !p.inside => {
                p.entry = pos;
                p.inside = true;
            }
            Some(_) => {}
        }
    }
    /// `Entity.handlePortal`: the entry block when the entity goes through
    /// (its cooldown then set to `delay`).
    pub fn handle(&mut self, allowed: bool, transition_time: i32, delay: i32) -> Option<BlockPos> {
        // processPortalCooldown
        if self.cooldown > 0 {
            self.cooldown -= 1;
        }
        let process = self.process.as_mut()?;
        if process.process(allowed, transition_time) {
            self.cooldown = delay;
            return Some(process.entry);
        }
        // hasExpired
        if process.time <= 0 {
            self.process = None;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_processor_counts_up_to_the_transition_time() {
        // `PortalProcessor.processPortalTeleportation` with an 80-tick
        // transition time (the default nether delay): the first 80 ticks
        // inside the portal do not send the entity, the 81st does. The
        // count is the same in 1.21.1 and 1.21.2; the test pins the 1.21.1
        // behaviour for this item's class.
        let mut process = Process {
            entry: BlockPos::new(3, 64, -2),
            time: 0,
            inside: true,
        };
        for _ in 0..80 {
            assert!(!process.process(true, 80));
            process.inside = true;
        }
        assert!(process.process(true, 80));
        assert_eq!(process.time, 81);
    }

    #[test]
    fn portal_processor_decays_outside_the_portal() {
        // `decayTick`: four ticks of portal time melt away per tick outside.
        let mut process = Process {
            entry: BlockPos::new(0, 64, 0),
            time: 10,
            inside: false,
        };
        assert!(!process.process(true, 0));
        assert_eq!(process.time, 6);
        assert!(!process.process(true, 0));
        assert_eq!(process.time, 2);
        assert!(!process.process(true, 0));
        assert_eq!(process.time, 0);
    }

    #[test]
    fn portal_processor_holds_without_permission() {
        // Inside the portal but not allowed through (`canUsePortal` false):
        // nothing leaves, and the time does not count up either
        // (`processPortalTeleportation` increments only when it may send).
        let mut process = Process {
            entry: BlockPos::new(0, 64, 0),
            time: 0,
            inside: true,
        };
        assert!(!process.process(false, 0));
        assert_eq!(process.time, 0);
    }

    #[test]
    fn portal_state_sends_through_at_once_for_end_portals() {
        // `Entity.handlePortal` with a 0 transition time (an End portal):
        // the entry comes back on the first tick inside, and the cooldown
        // is set to the entity delay.
        let entry = BlockPos::new(1, 2, 3);
        let mut state = PortalState::default();
        state.set_inside(entry, ENTITY_DELAY);
        assert_eq!(state.handle(true, 0, ENTITY_DELAY), Some(entry));
        assert_eq!(state.cooldown, ENTITY_DELAY);
        // The processor is dropped once its time has decayed to nothing.
        assert_eq!(state.handle(true, 0, ENTITY_DELAY), None);
        assert!(state.process.is_none());
        assert_eq!(state.cooldown, ENTITY_DELAY - 1);
    }

    #[test]
    fn portal_state_restarts_the_cooldown_while_cooling_down() {
        // `Entity.setAsInsidePortal` on an entity still on its portal
        // cooldown restarts the cooldown and starts no process.
        let entry = BlockPos::new(1, 2, 3);
        let mut state = PortalState {
            cooldown: 5,
            process: None,
        };
        state.set_inside(entry, ENTITY_DELAY);
        assert_eq!(state.cooldown, ENTITY_DELAY);
        assert!(state.process.is_none());
    }

    #[test]
    fn portal_state_holds_when_it_may_not_use_the_portal() {
        // Inside the portal but not allowed through (`canUsePortal` false):
        // nothing leaves, and the fresh process expires at once (`hasExpired`:
        // its time is still 0), so the next tick inside starts a new one.
        let entry = BlockPos::new(1, 2, 3);
        let mut state = PortalState::default();
        state.set_inside(entry, ENTITY_DELAY);
        assert_eq!(state.handle(false, 0, ENTITY_DELAY), None);
        assert_eq!(state.cooldown, 0);
        assert!(state.process.is_none());
    }
}
