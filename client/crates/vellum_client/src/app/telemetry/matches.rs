//! Match and game telemetry events (`match_started` and `game_finished`).

use std::collections::BTreeMap;
use std::time::Instant;

use kit_ui::input::Thermal;

use vellum_protocol::{DECKS, StartRequest};
use vellum_session::SessionId;
use vellum_session::protocol::{LossReason, OutcomeView, Side};
use vellum_telemetry::Event;

use super::{ErrorCounts, Kind};
use crate::field::GameMeasures;
use crate::session::ModeFactory;

/// The engine steps a decision the opponent searches for each level of the effort slider.
const WORK_PER_LEVEL: u64 = 400_000;

/// A `SessionCommand::Start` waiting for its session to start.
pub(super) struct PendingMatch {
    pub decks: Vec<String>,
    pub effort: String,
}

impl PendingMatch {
    pub(super) fn from_request(request: &StartRequest, modes: ModeFactory) -> Self {
        let key = |deck| deck_key(deck, modes.offers(request, deck));
        let deck = key(&request.deck);
        let theirs = (request.opponent_deck.as_deref()).map_or_else(|| deck.clone(), key);
        // The name the session records the opponent under, resolved as the session does.
        let opponent = vellum_session::ai::opponent(request);
        Self {
            decks: vec![deck, theirs],
            effort: effort_of(&opponent),
        }
    }
}

/// Metadata kept per started session so `game_finished` can join its `game` id and measure its
/// duration even if a previous game finishes after a new one starts.
pub(super) struct StartedGame {
    pub session: SessionId,
    pub game: Option<String>,
    pub started_at: Instant,
}

/// The thermal state a phone's host last reported, and the hottest since the current game
/// started. A desktop host reports none.
#[derive(Default)]
pub(super) struct Heat {
    now: Option<Thermal>,
    hottest: Option<Thermal>,
}

impl Heat {
    pub(super) fn report(&mut self, state: Thermal) {
        self.now = Some(state);
        self.hottest = self.hottest.max(self.now);
    }

    /// A game starts as hot as the device is now.
    pub(super) fn game_started(&mut self) {
        self.hottest = self.now;
    }

    /// The hottest state of the game that ended, for `max_thermal_state`.
    pub(super) fn take_hottest(&mut self) -> Option<&'static str> {
        let hottest = self.hottest.map(Thermal::word);
        self.hottest = self.now;
        hottest
    }
}

/// Builds the `game_finished` event from the game's outcome, measures, error counts and the
/// hottest thermal state reported during it.
pub(super) fn game_finished_event(
    outcome: &OutcomeView,
    turns: u32,
    duration_s: f64,
    measures: Option<&GameMeasures>,
    game_errors: ErrorCounts,
    game: Option<String>,
    max_thermal_state: Option<&str>,
) -> Event {
    let mut errors = BTreeMap::new();
    for kind in Kind::ALL {
        let count = game_errors.get(kind);
        if count > 0 {
            errors.insert(kind.name().to_owned(), count);
        }
    }
    Event::GameFinished {
        result: outcome_result(outcome).to_owned(),
        turns,
        duration_s,
        frame_ms: measures
            .and_then(|m| m.frame_ms)
            .map(|p| [p.p50, p.p95, p.p99]),
        breakdown: measures.map_or_else(Default::default, |m| m.breakdown.clone()),
        late_frames: measures.map(|m| m.late_frames),
        present_gap_ms: measures
            .and_then(|m| m.present_gap_ms)
            .map(|p| [p.p50, p.p95, p.p99, p.max]),
        input_lag_ms: measures
            .and_then(|m| m.input_lag_ms)
            .map(|p| [p.p50, p.p95, p.p99, p.max]),
        decision_thinking_ms: measures
            .and_then(|m| m.ai_think_ms)
            .map(|p| [p.p50, p.p95, p.p99, p.max]),
        decision_wall_ms: measures
            .and_then(|m| m.ai_wall_ms)
            .map(|p| [p.p50, p.p95, p.p99, p.max]),
        peak_memory_mb: measures.and_then(|m| m.peak_memory_bytes).map(megabytes),
        max_thermal_state: max_thermal_state.map(str::to_owned),
        errors,
        game,
    }
}

/// The key `deck`, or `"custom"` when `deck` is neither in [`DECKS`] nor `offered` by the
/// installed mode that the request names.
fn deck_key(deck: &str, offered: bool) -> String {
    if offered
        || deck == vellum_protocol::RANDOM_DECK
        || DECKS.iter().any(|choice| choice.key == deck)
    {
        deck.to_owned()
    } else {
        "custom".to_owned()
    }
}

/// The AI effort in levels parsed from the opponent agent name, or the agent name when it
/// carries no work.
fn effort_of(opponent: &str) -> String {
    let work = vellum_search::named_work(opponent).or_else(|| {
        opponent
            .rsplit_once('@')
            .and_then(|(_, work)| vellum_search::parse_work(work))
    });
    match work {
        Some(work) => (work / WORK_PER_LEVEL).to_string(),
        None => opponent.to_owned(),
    }
}

/// Bytes rounded to the nearest whole megabyte (2^20 bytes).
pub(super) fn megabytes(bytes: u64) -> u64 {
    const MB: u64 = 1 << 20;
    bytes.saturating_add(MB / 2) / MB
}

/// The `result` string `game_finished` sends for `outcome`.
fn outcome_result(outcome: &OutcomeView) -> &'static str {
    match outcome {
        OutcomeView::Win {
            reason: LossReason::Concede,
            ..
        } => "concession",
        OutcomeView::Win {
            winner: Side::YOU, ..
        } => "win",
        OutcomeView::Win { .. } => "loss",
        OutcomeView::Draw => "draw",
        OutcomeView::Stalled { .. } => "stalled",
    }
}
