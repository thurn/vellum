//! Omniscient [`InspectSnapshot`] capture on [`Game`].

use std::time::Instant;

use vellum_engine::event::Event;
use vellum_engine::{Large, Relayout};

use crate::sessions::{InspectSnapshot, InspectState, OpenDecisionSummary, SnapshotPhase};

use super::{At, Boards, Game, Open};

impl Game {
    /// Captures an omniscient [`InspectSnapshot`] of the current engine state without advancing
    /// the game.
    #[must_use]
    pub fn inspect_snapshot_now(&self) -> InspectSnapshot {
        self.inspect_snapshot(self.events(), None)
    }

    pub(crate) fn inspect_snapshot(
        &self,
        events: Vec<Event<Large>>,
        checkpoint_note: Option<String>,
    ) -> InspectSnapshot {
        let (phase, open_decision) = match &self.at {
            At::Human(id, Open::Decision(d)) => (
                SnapshotPhase::Deciding,
                Some(OpenDecisionSummary {
                    id: *id,
                    kind: d.kind.into(),
                    candidates: d.candidates.len(),
                }),
            ),
            At::Human(id, Open::Halt) => (SnapshotPhase::Halted(*id), None),
            At::Over { outcome, .. } => (SnapshotPhase::Over(*outcome), None),
            At::Stopped => (SnapshotPhase::Stopped, None),
            At::Human(_, Open::Proposal(_)) | At::Agent(_) | At::Playing => {
                (SnapshotPhase::Playing, None)
            }
        };
        let state = match &self.board {
            Boards::Small(b) => {
                let deciding = match &self.at {
                    At::Human(id, Open::Decision(d)) => Some((*id, d.relayout())),
                    _ => None,
                };
                InspectState::Small {
                    state: Box::new(b.state),
                    deciding,
                }
            }
            Boards::Large(b) => {
                let deciding = match &self.at {
                    At::Human(id, Open::Decision(d)) => Some((*id, d.relayout())),
                    _ => None,
                };
                InspectState::Large {
                    state: Box::new(b.state.clone()),
                    deciding,
                }
            }
        };
        InspectSnapshot {
            state,
            table: self.table.clone(),
            human: self.viewer,
            stops: self.stops_of(self.viewer),
            phase,
            open_decision,
            events,
            replay_log: self.replay.log.clone(),
            replay_human_answers: self.replay.human_answer_count(),
            replay_turn_checkpoints: self.replay.turn_checkpoints(),
            decision_index: self.replay.log.len(),
            captured_at: Instant::now(),
            checkpoint_note,
        }
    }
}
