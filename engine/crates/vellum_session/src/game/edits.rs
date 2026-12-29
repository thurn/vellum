//! Direct state edits on a live or replaying [`Game`], plus replay handling for `Entry::Reseed`
//! and `Entry::ChanceReset`.

use vellum_engine::edit::{Edit, EditError};
use vellum_engine::rng::SplitMix64;
use vellum_engine::state::Pending;
use vellum_engine::{
    Decision, GameTable, Large, Layout, Relayout, Seat, Small, State, check_state_based_actions,
    compute_decision, rederive,
};
use vellum_search::AgentDecision;

use crate::SessionError;
use crate::ai;
use crate::protocol::PlayerView;
use crate::replay::Entry;
use crate::save::EditEntry;

use super::boards::Board;
use super::{At, Boards, Game, Open, on_board};

/// Maximum SBA iterations run after an edit with `with_rules = true`.
const MAX_EDIT_SBA_ITERATIONS: usize = 64;

impl Game {
    /// Applies a direct state `edit` outside the rules, rebuilds derived state, checks invariants,
    /// discards the open decision, and recomputes it.
    ///
    /// Edits are legal only at a human decision or with the game paused (`At::Stopped`).
    /// Triggers and state-based actions run only when `with_rules` is `true`.
    ///
    /// On error (including an invariant violation), the game state is left unchanged.
    #[cold]
    pub fn edit(&mut self, edit: Edit<Large>, with_rules: bool) -> Result<PlayerView, EditError> {
        if !matches!(self.at, At::Human(..) | At::Stopped) {
            return Err(EditError::NotEditable);
        }
        self.apply_edit(edit, with_rules, false)?;
        Ok(self.view())
    }

    /// Applies `edit` on `self`, recording `Entry::Edit` and setting `self.replay.edited = true`.
    #[cold]
    pub(super) fn apply_edit(
        &mut self,
        edit: Edit<Large>,
        with_rules: bool,
        replaying: bool,
    ) -> Result<(), EditError> {
        if matches!(self.board, Boards::Small(_)) && edit.try_relayout::<Small>().is_none() {
            let (before, events) = match &self.board {
                Boards::Small(b) => (b.state, b.scratch.events.len()),
                Boards::Large(_) => unreachable!("matched Small"),
            };
            self.board.widen(&before, events);
        }

        let entry = on_board!(&self.board, b => {
            let local = edit.relayout();
            EditEntry::describe(&b.state, &self.table, &local, with_rules)
        })?;

        let before_board = self.board.snapshot();
        let before_events = on_board!(&self.board, b => b.scratch.events.len());

        match &mut self.board {
            Boards::Small(b) => {
                let local = edit.relayout();
                match try_apply_on_board(b, &self.table, local, with_rules) {
                    Ok(()) => {}
                    Err(EditError::Full) => {
                        let (before, events) = (b.state, b.scratch.events.len());
                        self.board.widen(&before, events);
                        let Boards::Large(large) = &mut self.board else {
                            unreachable!("widened to Large");
                        };
                        try_apply_on_board(large, &self.table, edit, with_rules)?;
                    }
                    Err(err) => return Err(err),
                }
            }
            Boards::Large(b) => {
                try_apply_on_board(b, &self.table, edit, with_rules)?;
            }
        }

        let next_decision = if !with_rules && self.board.outcome().is_none() {
            match self.recompute_decision() {
                Ok(d) => Some(d),
                Err(err) => {
                    self.board.restore(&before_board);
                    on_board!(&mut self.board, b => b.scratch.events.truncate(before_events));
                    return Err(err);
                }
            }
        } else {
            None
        };

        self.before_cast = None;
        self.passing = [None; Seat::MAX];
        self.passes_on = None;
        self.prompt = None;
        self.run = None;
        self.undo.clear();
        self.screens = Default::default();
        self.seen = on_board!(&self.board, b => b.state.step_position());
        self.replay.edited = true;
        self.replay.log.push(Entry::Edit(entry));

        if with_rules {
            self.at = At::Playing;
            if !replaying {
                while matches!(self.at, At::Playing) {
                    self.play_on(false);
                }
            }
        } else if let Some(outcome) = self.board.outcome() {
            self.at = At::Over {
                outcome,
                cause: None,
                hurt_by: None,
            };
        } else {
            let d = next_decision.expect("recomputed when !with_rules and no outcome");
            if self.human_decides(d.decider) {
                self.seq += 1;
                self.at = At::Human(self.decision_id(), Open::Decision(d));
            } else {
                self.at = At::Agent(d);
            }
        }
        Ok(())
    }

    /// Recomputes the open decision directly from the current state without running SBAs or
    /// triggers, widening to `Large` if `Small` runs out of capacity.
    fn recompute_decision(&mut self) -> Result<Decision<Large>, EditError> {
        if let Boards::Small(b) = &mut self.board {
            let events = b.scratch.events.len();
            if let Ok(d) = compute_decision(&b.state, &self.table, &mut b.scratch.events) {
                return Ok(d.relayout());
            }
            let before = b.state;
            self.board.widen(&before, events);
        }
        let Boards::Large(b) = &mut self.board else {
            unreachable!("widened to Large");
        };
        let d = compute_decision(&b.state, &self.table, &mut b.scratch.events)?;
        Ok(d)
    }

    /// Replays a recorded [`EditEntry`] from the choice log.
    #[cold]
    pub(super) fn replay_edit(&mut self, entry: &EditEntry) -> Result<(), SessionError> {
        let edit = on_board!(&self.board, b => entry.resolve(&b.state, &self.table))
            .map_err(|reason| self.parted(&reason))?;
        self.apply_edit(edit, entry.with_rules, true)
            .map_err(|err| self.parted(&err.to_string()))
    }

    /// Replays a recorded [`Entry::Reseed`], replacing that seat's agent with one seeded by `seed`.
    #[cold]
    pub(super) fn replay_reseed(&mut self, seat: u8, seed: u64) -> Result<(), SessionError> {
        let seat_id =
            Seat::try_new(seat).ok_or_else(|| self.parted(&format!("no seat {seat} to reseed")))?;
        let name = self
            .replay
            .agents
            .iter()
            .find(|(s, _)| *s == seat)
            .map(|(_, name)| name.clone())
            .ok_or_else(|| self.parted(&format!("seat {seat} has no agent to reseed")))?;
        let seats = self.replay.decks.len().max(self.seat_count());
        let new_agent = ai::seat_agent(&name, &self.table, seed, self.budget, seats)?;
        let slot = self.agent_mut(seat_id);
        slot.agent = new_agent;
        slot.next = AgentDecision(0);
        self.replay.edited = true;
        self.replay.log.push(Entry::Reseed { seat, seed });
        Ok(())
    }

    /// Replays a recorded [`Entry::ChanceReset`], reseeding the game's RNG and shuffling unseen
    /// library cards deterministically so subsequent unrecorded draws diverge from the pre-reset
    /// stream while preserving every card whose position a player knows.
    #[cold]
    pub(super) fn replay_chance_reset(&mut self, seed: u64) {
        self.replay.edited = true;
        self.replay.log.push(Entry::ChanceReset { seed });
        let new_seed = if seed != 0 {
            seed
        } else {
            SplitMix64::new(
                self.replay.seed ^ 0x517c_c1b7_2722_0a95 ^ (self.replay.log.len() as u64),
            )
            .next_u64()
        };
        on_board!(&mut self.board, b => {
            b.state.reseed(new_seed);
            b.state.shuffle_unseen_libraries();
        });
    }
}

/// Applies `edit` on `b`, rebuilds derived state, optionally runs SBAs, and checks invariants.
/// Restores `b.state` and `b.scratch.events` if any step fails.
fn try_apply_on_board<L: Layout>(
    b: &mut Board<L>,
    table: &GameTable,
    edit: Edit<L>,
    with_rules: bool,
) -> Result<(), EditError> {
    checked_change(b, table, with_rules, |b| {
        vellum_engine::edit::apply(&mut b.state, table, edit)
    })
}

/// Setup and console edits both need to roll back a failed change before retrying in Large.
pub(super) fn checked_change<L: Layout>(
    b: &mut Board<L>,
    table: &GameTable,
    with_rules: bool,
    change: impl FnOnce(&mut Board<L>) -> Result<(), EditError>,
) -> Result<(), EditError> {
    let before = State::clone(&b.state);
    let events_len = b.scratch.events.len();
    let result = (|| -> Result<(), EditError> {
        change(b)?;
        rederive(&mut b.state, table)?;
        if with_rules {
            for _ in 0..MAX_EDIT_SBA_ITERATIONS {
                if b.state.outcome().is_some() || !matches!(b.state.pending(), Pending::None) {
                    break;
                }
                let acted = check_state_based_actions(&mut b.state, table, &mut b.scratch.events)?;
                rederive(&mut b.state, table)?;
                if !acted {
                    break;
                }
            }
        }
        b.state.check_invariants(table)?;
        Ok(())
    })();
    if result.is_err() {
        b.state = before;
        b.scratch.events.truncate(events_len);
    }
    result
}
