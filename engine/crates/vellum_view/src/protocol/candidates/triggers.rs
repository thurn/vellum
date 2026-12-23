//! The candidates of a decision to put waiting triggered abilities on the stack.

use vellum_engine::{GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::super::{Candidate, ObjectId};

/// Putting the waiting trigger at `index` on the stack.
pub(in crate::protocol) fn trigger<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    index: L::Index,
) -> (Msg, Candidate) {
    let trigger = obs.triggers()[Into::<usize>::into(index)];
    (
        Msg::prompt_candidate_trigger(t.def(trigger.of.card).face_name(trigger.of.face)),
        Candidate::Trigger {
            index: index.into(),
            source: trigger.of.source.map(|r| ObjectId::of(r.slot)),
            ability: trigger.of.ability.number(),
        },
    )
}
