//! The creaking heart block (`CreakingHeartBlock`): its state follows the
//! pale oak logs on both ends of its axis. The block entity (protector,
//! particles, resin) lives with the entities in the client.
use super::{Behaviours, LevelAccess, Sim, Ticks, update::rel};
use crate::registry::BlockStateId;
use horizon_core::{geometry::Direction, position::BlockPos};

/// `Direction.Axis.getDirections()`.
fn axis_directions(axis: &str) -> [Direction; 2] {
    match axis {
        "x" => [Direction::West, Direction::East],
        "z" => [Direction::North, Direction::South],
        _ => [Direction::Down, Direction::Up],
    }
}

impl<L: LevelAccess + ?Sized> Sim<'_, L> {
    /// `CreakingHeartBlock.hasRequiredLogs`: pale oak logs along the axis.
    pub(crate) fn heart_has_required_logs(&self, state: BlockStateId, pos: BlockPos) -> bool {
        let b = self.b;
        let axis = b.table.text(state, b.props.axis);
        axis_directions(axis).into_iter().all(|d| {
            let neighbour = self.state(rel(pos, d));
            b.in_set(neighbour, &b.tags.pale_oak_logs)
                && b.table.text(neighbour, b.props.axis) == axis
        })
    }
    /// `CreakingHeartBlock.updateState`: an uprooted heart with its logs goes
    /// dormant; waking to `ACTIVE` is the block entity's server tick, never
    /// this placement/shape update (1.21.4 wakes it here at night).
    pub(crate) fn heart_update_state(&self, state: BlockStateId, pos: BlockPos) -> BlockStateId {
        let b = self.b;
        let uprooted = b.table.text(state, b.props.creaking_heart_state) == "uprooted";
        if uprooted && self.heart_has_required_logs(state, pos) {
            b.table
                .set_text(state, b.props.creaking_heart_state, "dormant")
        } else {
            state
        }
    }
    /// `CreakingHeartBlock.tick` (scheduled by `updateShape`).
    pub(crate) fn heart_tick(&mut self, state: BlockStateId, pos: BlockPos) {
        let next = self.heart_update_state(state, pos);
        if next != state {
            self.set_block_and_update(pos, next);
        }
    }
    /// `CreakingHeartBlock.getStateForPlacement` after the axis is set.
    pub(crate) fn heart_placement(&self, state: BlockStateId, pos: BlockPos) -> BlockStateId {
        self.heart_update_state(state, pos)
    }
}

impl Behaviours {
    /// `CreakingHeartBlock.hasRequiredLogs`.
    pub fn creaking_heart_has_logs<L: LevelAccess + ?Sized>(
        &self,
        level: &mut L,
        ticks: &mut Ticks,
        pos: BlockPos,
        state: BlockStateId,
    ) -> bool {
        self.sim(level, ticks).heart_has_required_logs(state, pos)
    }
}
