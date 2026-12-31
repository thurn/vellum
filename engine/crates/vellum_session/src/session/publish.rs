//! Publishing views, handling concessions and clicks, and journaling view summaries.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::sync::{Arc, PoisonError};

use serde_json::json;

use super::Shared;
use crate::game::Game;
use crate::ledger::FinishedGame;
use crate::prompt::{ClickReply, ClickRequest};
use crate::protocol::{PlayerView, Status};
use crate::sessions::inspect::RecentEvents;
use crate::sessions::{OpenDecisionSummary, ThreadState};
use crate::{SessionError, journal};
use vellum_engine::Seat;

/// Sends the game's view and reports whether the session was replaced. A stops change can
/// re-emit an already answered decision, so only play may reopen it.
pub(super) fn publish_view(
    game: &mut Game,
    mut view: PlayerView,
    reopen: bool,
    shared: &Shared,
    replay: Option<&Path>,
    recent_events: &mut RecentEvents,
    emit: &mut impl FnMut(PlayerView),
) -> bool {
    let open = game.open();
    save_view(game, &mut view, shared, replay, open.is_some());
    journal::debug("view", view_kind(&view), view_summary(game, &view));
    let open_summary = match &view.status {
        Status::Deciding { decision } => Some(OpenDecisionSummary {
            id: decision.id,
            kind: decision.kind,
            candidates: decision.candidates.len(),
        }),
        _ => None,
    };
    let thread_state = if shared.inline {
        ThreadState::Inline
    } else {
        thread_state(&view.status)
    };
    shared.status.on_view(
        game.session(),
        view.turn.number,
        game.replay().log.len(),
        open_summary,
        thread_state,
    );
    if shared.status.inspect_enabled() {
        recent_events.push_batch(game.events());
        let snap = game.inspect_snapshot(recent_events.snapshot(), None);
        shared
            .status
            .publish_inspect(game.session(), Arc::new(snap));
    }
    // A change of seat control publishes a new view that opens the decision.
    // A rejoining guest may already control their seat. In that case no new
    // view follows, so the decision shown here must accept an answer.
    if reopen && open.is_some() && shared.conceded.load(Ordering::Relaxed) == 0 {
        let pending = shared
            .handing
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if pending
            .iter()
            .all(|&(seat, hand)| game.handed(seat) == hand)
        {
            *shared.open.lock().unwrap_or_else(PoisonError::into_inner) = open;
        }
    }
    if shared.detached.load(Ordering::Relaxed) {
        return shared.conceded.load(Ordering::Relaxed) == 0;
    }
    game.publish_review(&view);
    if let Some(series) = &shared.series {
        series.publish(game, view);
    } else {
        game.publish_seats();
        emit(view);
    }
    false
}

/// Stage the match result before the replay writer can commit a terminal game.
fn save_view(
    game: &mut Game,
    view: &mut PlayerView,
    shared: &Shared,
    replay: Option<&Path>,
    open: bool,
) {
    let over = matches!(view.status, Status::Over { .. });
    // A human who loses or concedes a game of more than two leaves it, and the game goes on
    // without them. Once every human has left, no decision of theirs follows to save at. The
    // replay is saved at the first agent's decision after the last leaves, so that it records
    // that they left and the next launch does not resume the game from a decision before it
    // (`Sessions::resume_latest`). A replay saved between decisions, part way through a step,
    // does not replay.
    let leaving = game.every_human_left()
        && matches!(view.status, Status::Thinking | Status::Stopped)
        && !shared.left_saved.replace(true);
    // A restored editor uses the terminal board without finishing the game a second time.
    let restored = over
        && shared
            .series
            .as_ref()
            .is_some_and(crate::sessions::LiveMatch::settled);
    let mut decides = !restored && (open || over || leaving);
    if over
        && !restored
        && let Some(series) = &shared.series
        && let Err(error) = series.stage(game)
    {
        journal::write_failed("match", &error);
        decides = false;
        view.status = Status::Stopped;
    }
    if over || leaving {
        game.mark_ended();
    }
    let mut completion = shared.ledger.as_ref().and_then(|ledger| {
        let finished = FinishedGame::new(replay, game.replay(), view, game.winners())?;
        Some((Arc::clone(ledger), finished))
    });
    let mut replay_saved = replay.is_none();
    if let Some(path) = replay
        && let Some(writer) = &shared.writer
        && decides
    {
        // The writer thread writes the file while the view goes out, so the file on disk can
        // be some decisions behind until the next flush (see `crate::writer`).
        let submitted = match game.replay().to_bytes() {
            Ok(bytes) => writer.submit(path, bytes, completion.take()),
            Err(e) => {
                journal::write_failed("replay", &e);
                false
            }
        };
        if over || leaving {
            replay_saved = submitted && writer.flush();
        }
    }
    if let Some(latest) = &shared.latest
        && decides
    {
        *latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(game.replay().clone());
    }
    // The writer records games with replays once their final replay is in place. A session
    // with no replay directory can record the result here.
    if over && !restored && !replay_saved && shared.series.is_some() {
        view.status = Status::Stopped;
    }
    if over && !restored && replay_saved {
        if let Some((ledger, game)) = completion {
            ledger.record_end(&game);
        }
        if let Some(path) = replay
            && let Some(finished) = shared.finished.take()
        {
            finished(path);
        }
    }
}

/// Applies a requested concession once, the lowest seat's first if several humans conceded. A
/// subgame concession leaves the session running, and so does one that takes a human out of a
/// game of more than two, which goes on without them while they watch. The queued wake-up can
/// arrive after the thread has already handled the request. A concession that the game cannot
/// take yet, between decisions, stays pending.
pub(super) fn take_concession(game: &mut Game, shared: &Shared) -> Option<PlayerView> {
    loop {
        let pending = shared.conceded.load(Ordering::Relaxed);
        if pending == 0 {
            return None;
        }
        let index = pending.trailing_zeros();
        let bit = 1 << index;
        let seat = Seat::ALL[usize::try_from(index).expect("a seat index fits in usize")];
        if game.concedes_nothing(seat) {
            shared.conceded.fetch_and(!bit, Ordering::Relaxed);
            continue;
        }
        let view = game.concede_as(seat)?;
        if !ends(&view) {
            shared.conceded.fetch_and(!bit, Ordering::Relaxed);
        }
        return Some(view);
    }
}

/// Whether a concession's view ends the session: the game is over, or it stopped as the human
/// watching it after they left conceded again.
pub(super) fn ends(view: &PlayerView) -> bool {
    matches!(view.status, Status::Over { .. } | Status::Stopped)
}

/// Takes a click on the game's open prompt and tells its sender what it did. A click that
/// answers the prompt closes the decision, and the game then plays on.
pub(super) fn click(
    game: &mut Game,
    shared: &Shared,
    request: ClickRequest,
    response: &Sender<Result<ClickReply, SessionError>>,
) {
    let clicked = game.click(request);
    if matches!(clicked, Ok(ClickReply::Answered)) {
        // The decision is closed before the click's sender hears so.
        *shared.open.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
    let _ = response.send(clicked);
}

/// A command the session accepted that the game then refused: the two disagree on what is open.
pub(super) fn refused(e: &SessionError) {
    journal::error(
        "session",
        format!("the game refused a command: {e}"),
        json!(e),
    );
}

fn thread_state(status: &Status) -> ThreadState {
    match status {
        Status::Thinking => ThreadState::Thinking,
        // A shortcut proposal waits for a human: the one asked to answer it, or the
        // others the proposer waits on.
        Status::Deciding { .. }
        | Status::WaitingForHuman
        | Status::Proposed { .. }
        | Status::AwaitingResponses { .. } => ThreadState::WaitingForHuman,
        Status::Stopped | Status::Over { .. } => ThreadState::Stopped,
        Status::Idle | Status::Playing => ThreadState::Playing,
    }
}

fn view_kind(view: &PlayerView) -> &'static str {
    match view.status {
        Status::Deciding { .. } => "deciding",
        Status::Thinking => "thinking",
        Status::WaitingForHuman => "waiting_for_human",
        Status::Idle => "idle",
        Status::Playing => "playing",
        Status::Stopped => "stopped",
        Status::Over { .. } => "over",
        Status::Proposed { .. } => "proposed",
        Status::AwaitingResponses { .. } => "awaiting_responses",
    }
}

/// Where a view stands, in a line of the journal: enough to find it in the replay.
fn view_summary(game: &Game, view: &PlayerView) -> serde_json::Value {
    let mut summary = json!({
        "session": game.session().0,
        "log": game.replay().log.len(),
        "turn": view.turn.number,
        "step": view.turn.step,
        "events": view.events.len(),
        "stack": view.stack.len(),
    });
    if let Status::Deciding { decision } = &view.status {
        summary["decision"] = json!(decision.id.seq);
        summary["kind"] = json!(decision.kind);
        summary["candidates"] = json!(decision.candidates.len());
    }
    if view.undone {
        summary["undone"] = json!(true);
    }
    summary
}
