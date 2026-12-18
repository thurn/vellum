//! Omniscient engine state snapshots for the debug console (`inspect` commands).

use std::collections::VecDeque;
use std::path::Path;
use std::time::{Duration, Instant};

use vellum_engine::event::Event;
use vellum_engine::{
    CardTable, Decision, GameTable, Large, Layout, Outcome, Scratch, Seat, Small, State, observe,
};
use vellum_search::Budget;

use crate::game::Game;
use crate::protocol::{DecisionId, Moment, PlayerView, SessionId, StopsSetting, player_view};
use crate::replay::{Entry, FORMAT_VERSION, ReplayFile};
use crate::sessions::OpenDecisionSummary;

/// Maximum number of recent engine events kept in an [`InspectSnapshot`].
pub const MAX_EVENTS: usize = 200;

/// Full engine state in whichever layout (`Small` or `Large`) the game currently uses.
#[derive(Clone)]
pub enum InspectState {
    Small {
        state: Box<State<Small>>,
        deciding: Option<(DecisionId, Decision<Large>)>,
    },
    Large {
        state: Box<State<Large>>,
        deciding: Option<(DecisionId, Decision<Large>)>,
    },
}

/// What the game's session loop was doing when the snapshot was captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotPhase {
    Deciding,
    Halted(DecisionId),
    Playing,
    Stopped,
    Over(Outcome),
}

/// Point-in-time omniscient snapshot of a game for console inspection commands.
#[derive(Clone)]
pub struct InspectSnapshot {
    pub state: InspectState,
    pub table: GameTable,
    pub human: Seat,
    pub stops: StopsSetting,
    pub phase: SnapshotPhase,
    pub open_decision: Option<OpenDecisionSummary>,
    pub events: Vec<Event<Large>>,
    pub replay_log: Vec<Entry>,
    pub replay_human_answers: usize,
    pub replay_turn_checkpoints: Vec<u16>,
    pub decision_index: usize,
    pub captured_at: Instant,
    pub checkpoint_note: Option<String>,
}

impl InspectSnapshot {
    /// How old this snapshot is relative to `Instant::now()`.
    #[must_use]
    pub fn age(&self) -> Duration {
        self.captured_at.elapsed()
    }

    /// Builds a fresh [`PlayerView`] from this snapshot's state and table without touching the
    /// game thread.
    #[must_use]
    pub fn build_player_view(&self) -> PlayerView {
        self.build_view_for_snapshot()
    }

    fn build_view_for_snapshot(&self) -> PlayerView {
        match &self.state {
            InspectState::Small { state, deciding } => {
                use vellum_engine::Relayout as _;
                let d = deciding.as_ref().map(|(id, d)| (*id, d.relayout()));
                build_view_for(
                    state,
                    &self.table,
                    self.human,
                    self.stops,
                    self.phase,
                    d.as_ref(),
                )
            }
            InspectState::Large { state, deciding } => build_view_for(
                state,
                &self.table,
                self.human,
                self.stops,
                self.phase,
                deciding.as_ref(),
            ),
        }
    }
}

fn build_view_for<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    human: Seat,
    stops: StopsSetting,
    phase: SnapshotPhase,
    deciding: Option<&(DecisionId, Decision<L>)>,
) -> PlayerView {
    let mut scratch = Scratch::default();
    let obs = observe(state, table, &mut scratch, human);
    let moment = match phase {
        SnapshotPhase::Deciding => match deciding {
            Some((id, decision)) => Moment::Deciding(*id, decision, None),
            None => Moment::Playing,
        },
        SnapshotPhase::Halted(id) => Moment::Halted(id),
        SnapshotPhase::Playing => Moment::Playing,
        SnapshotPhase::Stopped => Moment::Stopped,
        SnapshotPhase::Over(outcome) => Moment::Over {
            outcome,
            cause: None,
            hurt_by: None,
        },
    };
    player_view(table, obs, moment, stops, &[])
}

/// Rolling buffer of the last [`MAX_EVENTS`] engine events, maintained only when console
/// inspection is enabled.
#[derive(Default)]
pub(crate) struct RecentEvents {
    events: VecDeque<Event<Large>>,
}

impl RecentEvents {
    pub(crate) fn push_batch(&mut self, batch: Vec<Event<Large>>) {
        for event in batch {
            if self.events.len() >= MAX_EVENTS {
                self.events.pop_front();
            }
            self.events.push_back(event);
        }
    }

    pub(crate) fn snapshot(&self) -> Vec<Event<Large>> {
        self.events.iter().cloned().collect()
    }
}

/// Replays the save at `path` into a synchronous [`Game`] to produce an [`InspectSnapshot`].
/// If replaying the full log panics or fails, falls back to the last usable turn-start
/// checkpoint in the replay log and notes that in [`InspectSnapshot::checkpoint_note`].
///
/// # Errors
///
/// Returns an error string if the save cannot be loaded or neither the full replay nor any
/// checkpoint can be replayed.
pub fn inspect_replay_file(
    cards: &'static CardTable,
    path: &Path,
    budget: Budget,
    shortcuts: &'static [&'static vellum_card::ShortcutDef],
) -> Result<InspectSnapshot, String> {
    let file = ReplayFile::load(path, cards)
        .map_err(|err| format!("could not load {}: {err}", path.display()))?;
    let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Game::from_replay_with_shortcuts(cards, &file, SessionId(0), budget, shortcuts)
    }));
    let failure_reason = match attempt {
        Ok(Ok((game, _view))) => {
            return Ok(game.inspect_snapshot(game.events(), None));
        }
        Ok(Err(err)) => err.to_string(),
        Err(payload) => panic_payload_text(&*payload),
    };

    for entry in file.log.iter().rev() {
        let Entry::Checkpoint(cp) = entry else {
            continue;
        };
        if cp.lingering.is_some() || cp.outer.is_some() || cp.elapsed.is_some() {
            continue;
        }
        let rebuilt = ReplayFile {
            format_version: FORMAT_VERSION,
            chooser: None,
            from: Some(Box::new((**cp).clone())),
            log: Vec::new(),
            ..file.clone()
        };
        let cp_attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Game::from_replay_with_shortcuts(cards, &rebuilt, SessionId(0), budget, shortcuts)
        }));
        if let Ok(Ok((game, _view))) = cp_attempt {
            let note = format!(
                "replay panicked ({failure_reason}); showing checkpoint at turn {}",
                cp.turn
            );
            return Ok(game.inspect_snapshot(game.events(), Some(note)));
        }
    }

    Err(format!(
        "could not replay {}: {failure_reason} (no usable checkpoint found)",
        path.display()
    ))
}

fn panic_payload_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".to_owned())
}
