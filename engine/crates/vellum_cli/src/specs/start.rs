//! Starting a moment's game: live from one seat for the page ([`start`], whose game
//! [`prepare`] sets up), or as one shared game publishing both seats for a review
//! ([`start_review`]).

use std::sync::{Arc, PoisonError};

use vellum_engine::{DecisionKind, GameTable, Large, State};
use vellum_scenario::{Action, Pick, Scenario};
use vellum_search::GameAgent;
use vellum_session::protocol::{
    Candidate, CandidateIndex, DecisionId, GameEvent, ObjectId, PlayerView, Side,
};
use vellum_session::{
    Deal, GameUpdate, Prepared, ReviewViews, Seat, SessionError, SessionId, Sessions, Status,
    StopsSetting,
};

use super::auto::targets_left;
use super::{Moment, View};
use crate::Catalog;
use crate::boards::{self, Scripted, Shared};

/// Where a moment's game stood when it emitted a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Still being set up: the page never shows it.
    Setup,
    /// Playing out the moment's own actions, which the page animates.
    Play,
    /// Every action taken: the human plays on.
    Live,
}

/// The scenarios whose moments' games panic on their session's thread once their first view
/// is out: a test's stand-in for a script that breaks its checks.
pub static FAULTS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// Whether a test has a panic injected into the games of `board` ([`FAULTS`]).
pub(super) fn is_faulted(board: &Scenario) -> bool {
    let faults = FAULTS.lock().unwrap_or_else(PoisonError::into_inner);
    faults.contains(&board.name)
}

/// A board's starting position in the layout that holds it: Small, or Large where Small refuses
/// the deal, as it does a game for ante.
#[derive(Clone)]
pub(super) enum Position {
    Small(GameTable, Box<State>),
    Large(GameTable, Box<State<Large>>),
}

impl Position {
    pub(super) fn of(catalog: &'static Catalog, board: &Scenario) -> Result<Position, String> {
        if let Ok((table, state)) = vellum_scenario::position(catalog.cards, board) {
            return Ok(Position::Small(table, Box::new(state)));
        }
        vellum_scenario::position_in(catalog.cards, board)
            .map(|(table, state)| Position::Large(table, Box::new(state)))
            .map_err(|e| e.to_string())
    }
}

/// A moment's game ready to start, in the layout its board needs.
pub enum PreparedMoment {
    Small(Box<Prepared>),
    Large(Box<Prepared<Large>>),
}

impl PreparedMoment {
    /// Starts it in `sessions` ([`Sessions::start_prepared`]).
    ///
    /// # Errors
    ///
    /// When the session refuses it.
    pub fn start(self, sessions: &Sessions) -> Result<SessionId, SessionError> {
        match self {
            PreparedMoment::Small(prepared) => sessions.start_prepared(*prepared),
            PreparedMoment::Large(prepared) => sessions.start_prepared(*prepared),
        }
    }

    /// Starts it with both seats played by hand ([`Sessions::start_review`]).
    fn review(self, sessions: &Sessions, emit: ReviewViews) -> Result<SessionId, SessionError> {
        match self {
            PreparedMoment::Small(prepared) => sessions.start_review(*prepared, emit),
            PreparedMoment::Large(prepared) => sessions.start_review(*prepared, emit),
        }
    }
}

/// Starts `moment` in its own [`Sessions`], seen from `view`, each view sent to `emit` with the
/// phase it was emitted in. Scripts that fail report to the view's phase as `Live` with the
/// failure.
pub fn start(
    catalog: &'static Catalog,
    moment: &'static Moment,
    view: View,
    emit: impl Fn(GameUpdate, Phase) + Send + Sync + 'static,
) -> Result<(Sessions, Shared), String> {
    start_guarded(catalog, moment, view, None, emit)
}

/// [`start`], the session's thread owning `guard`, if given, which tells of its panic.
pub fn start_guarded(
    catalog: &'static Catalog,
    moment: &'static Moment,
    view: View,
    guard: Option<crate::panics::Guard>,
    emit: impl Fn(GameUpdate, Phase) + Send + Sync + 'static,
) -> Result<(Sessions, Shared), String> {
    start_guarded_from(catalog, moment, view, guard, None, false, emit)
}

/// [`start_guarded`], reusing a prebuilt starting position when the caller plays the
/// same board from both seats. Such a caller's game from the opponent's seat takes the same
/// actions as the one from the human's, so only the human's has a debug build's engine check
/// itself, which was about a sixth of the cost of a play.
pub(super) fn start_guarded_from(
    catalog: &'static Catalog,
    moment: &'static Moment,
    view: View,
    guard: Option<crate::panics::Guard>,
    position: Option<Position>,
    recording: bool,
    emit: impl Fn(GameUpdate, Phase) + Send + Sync + 'static,
) -> Result<(Sessions, Shared), String> {
    let checked = position.is_none() || view == View::Yours;
    let (prepared, shown) = prepare_from(catalog, moment, view, guard, position)?;
    let progress = Arc::clone(&shown.progress);
    let sessions = Sessions::new(catalog.cards, None, move |update| {
        let (update, phase) = shown.show(update);
        emit(update, phase);
    })
    .with_shortcuts(catalog.shortcuts);
    let sessions = if checked {
        sessions
    } else {
        sessions.without_engine_checks()
    };
    match prepared {
        PreparedMoment::Small(p) if recording => sessions.start_recording(*p),
        PreparedMoment::Large(p) if recording => sessions.start_recording(*p),
        live => live.start(&sessions),
    }
    .map_err(|e| e.to_string())?;
    Ok((sessions, progress))
}

/// The targets that `moment`'s actions leave out at their end because the scenario takes them
/// silently, each the only one there was, where the human would be asked for them:
///
/// - The sole player a spell just cast can target. Setup that goes straight from the cast to
///   resolution replays that avatar click.
/// - What is left of the targets a count announced. The human picks them all in one prompt with
///   the count, so stopping between them would show a prompt no player sees.
///
/// A trigger's sole target is automatic even for the human, so replaying it would leave the
/// script waiting through the trigger's question.
fn setup_targets(catalog: &'static Catalog, moment: &Moment, viewer: Seat) -> Vec<Action> {
    let mut actions = [moment.board.actions, moment.play].concat();
    let sole_player = moment.play.is_empty()
        && matches!(actions[..], [.., Action::Cast { player, .. }, Action::Resolve]
            if player == viewer);
    while let Some(Action::Resolve) = actions.last() {
        actions.pop();
    }
    let left = targets_left(&actions, viewer);
    let cause = (actions.iter().rev()).find(|action| !matches!(action, Action::Answer { .. }));
    let casts = matches!(cause, Some(Action::Cast { .. }));
    let counted = left > 0 && (casts || matches!(cause, Some(Action::Activate { .. })));
    if !sole_player && !counted {
        return Vec::new();
    }
    // The position a `Resolve` begins from holds the answers taken silently before it.
    actions.push(Action::Resolve);
    let board = moment.board.actions(actions.leak());
    let Ok(positions) = vellum_scenario::trace(catalog.cards, &board) else {
        return Vec::new();
    };
    // A count after a cast is a trigger's where an ability is on top of the spell.
    let of_trigger = |p: &vellum_scenario::Position| {
        counted && casts && !p.stack.last().is_some_and(|top| top.spell)
    };
    positions
        .last()
        .filter(|p| !of_trigger(p))
        .into_iter()
        .flat_map(|p| &p.forced)
        .map(|forced| forced.answer)
        .filter(|a| {
            matches!(
                a,
                Action::Answer {
                    kind: DecisionKind::Target,
                    pick,
                    player,
                } if *player == viewer && (counted || matches!(pick, Pick::Player { .. }))
            )
        })
        .take(if counted { left } else { usize::MAX })
        .collect()
}

/// The game of `moment` seen from `view`, set up for a session to start
/// (`Sessions::start_prepared`), and what turns each view that game emits into the one the
/// viewer is shown ([`Shown::show`]). The session's thread owns `guard`, if given, which tells
/// of its panic. [`start`] starts it in sessions of its own; the client's autoplayer starts it
/// in the app's session, on the calling thread.
///
/// # Errors
///
/// When the moment's board cannot be set up, or its scripts name an action the game cannot
/// take.
pub fn prepare(
    catalog: &'static Catalog,
    moment: &'static Moment,
    view: View,
    guard: Option<crate::panics::Guard>,
) -> Result<(PreparedMoment, Shown), String> {
    prepare_from(catalog, moment, view, guard, None)
}

fn prepare_from(
    catalog: &'static Catalog,
    moment: &'static Moment,
    view: View,
    guard: Option<crate::panics::Guard>,
    position: Option<Position>,
) -> Result<(PreparedMoment, Shown), String> {
    let progress = Shared::default();
    // An `AdvanceTo` or a `Resolve` holds the scripts rather than being taken.
    let targets = setup_targets(catalog, moment, view.seat());
    let replayed = if moment.play.is_empty() {
        targets.len()
    } else {
        0
    };
    let setup = replayed
        + moment
            .board
            .actions
            .iter()
            .filter(|a| !matches!(a, Action::AdvanceTo { .. } | Action::Resolve))
            .count();
    // A trailing `AdvanceTo` holds the hand-over until the game reaches its turn.
    if let Some(Action::AdvanceTo { turn, .. }) =
        moment.board.actions.iter().chain(moment.play).last()
    {
        boards::lock(&progress).until = Some(*turn);
    }
    let position = match position {
        Some(position) => position,
        None => Position::of(catalog, &moment.board)?,
    };
    let actions = || {
        moment
            .board
            .actions
            .iter()
            .chain(moment.play)
            .chain(&targets)
    };
    let actions: Vec<Action> = actions().copied().collect();
    let set_up = SetUp {
        moment,
        actions: &actions,
        view,
        progress: &progress,
        guard,
    };
    let prepared = match position {
        Position::Small(table, state) => {
            PreparedMoment::Small(Box::new(set_up.prepared(table, *state)?))
        }
        Position::Large(table, state) => {
            PreparedMoment::Large(Box::new(set_up.prepared(table, *state)?))
        }
    };
    let shown = Shown {
        progress,
        setup,
        first: std::sync::atomic::AtomicBool::new(true),
        name: moment.board.name,
    };
    Ok((prepared, shown))
}

/// What a moment's game is prepared from, whatever layout its board is dealt in.
struct SetUp<'a> {
    moment: &'a Moment,
    /// The board's actions, the moment's own, and the targets a scenario takes silently.
    actions: &'a [Action],
    view: View,
    progress: &'a Shared,
    guard: Option<crate::panics::Guard>,
}

impl SetUp<'_> {
    /// The game from `state`, a script in each seat.
    fn prepared<L: Deal>(self, table: GameTable, state: State<L>) -> Result<Prepared<L>, String> {
        let human = self.view.seat();
        let agent = |seat: Seat, guard: Option<crate::panics::Guard>| {
            let progress = Arc::clone(self.progress);
            let agent = Scripted::with_actions(self.actions.iter(), seat, &table, progress)?;
            let agent = match guard {
                Some(guard) => agent.guarded(guard),
                None => agent,
            };
            Ok::<_, String>(Box::new(agent) as Box<dyn GameAgent + Send>)
        };
        // Every other seat plays its own part of the script. The first holds the guard,
        // which is dropped with its agent as the session's thread unwinds.
        let mut guard = self.guard;
        let agents = state
            .players_in_turn_order(state.opponents_of(human))
            .map(|seat| Ok::<_, String>((seat, agent(seat, guard.take())?)))
            .collect::<Result<Vec<_>, _>>()?;
        let handed = Arc::clone(self.progress);
        Ok(Prepared {
            rolls: self.moment.board.setup.rolls.to_vec(),
            agents,
            stand_in: agent(human, None)?,
            scripted: true,
            hand_over: Some(Box::new(move || boards::lock(&handed).done())),
            table,
            state,
            human,
            stops: StopsSetting::SMART,
        })
    }
}

/// What turns each view a moment's game emits into the one its viewer is shown, with the
/// phase the game was in when it emitted it ([`prepare`]).
pub struct Shown {
    progress: Shared,
    /// How many of the board's actions set the moment up before the page shows it.
    setup: usize,
    /// Whether no view has been shown yet.
    first: std::sync::atomic::AtomicBool,
    /// The board's name, which [`FAULTS`] lists.
    name: &'static str,
}

impl Shown {
    /// The view the viewer is shown of `update`, and the phase the game was in when it emitted
    /// it. Call it on the thread that emits, as the game emits each view: the phase is read
    /// from the scripts' progress at that moment.
    pub fn show(&self, update: GameUpdate) -> (GameUpdate, Phase) {
        if !self.first.swap(false, std::sync::atomic::Ordering::Relaxed)
            && FAULTS.lock().unwrap().contains(&self.name)
        {
            panic!("a fault injected into {:?}", self.name);
        }
        // The emitting thread is the one the scripts answer on, so this is the phase the view
        // was made in. Views are published before the stand-in answers, so the hand-over sees
        // the turn this one shows.
        let mut p = boards::lock(&self.progress);
        p.turn = update.view.turn.number;
        let phase = if p.taken < self.setup {
            Phase::Setup
        } else if p.done() {
            Phase::Live
        } else {
            Phase::Play
        };
        drop(p);
        let mut update = update;
        if phase != Phase::Live
            && let Status::Deciding { decision } = &update.view.status
        {
            // A stand-in answers the viewer's decisions until the actions are taken, at once:
            // the viewer watches the game go on through them, each held as long as its events
            // take to follow (the opponent's ability on the stack, read before it resolves), as
            // the app holds the opponent's play. The spell or ability whose resolution asked
            // stays on the stack they watch, where the decision kept it for the one deciding
            // (`PlayerView::resolving_index`): a view that only plays on has no other word of
            // it, and what draws the table would take it for gone. A decision's view never
            // lists it on the stack (`Table::of`), so it goes in even when an entry there
            // reads the same: a second trigger of one ability.
            let resolving = decision.resolving.clone();
            if let Some((at, resolving)) = update.view.resolving_index().zip(resolving) {
                update.view.stack.insert(at, resolving);
            }
            update.view.status = Status::Playing;
        }
        (update, phase)
    }
}

/// Run the setup in one shared game, then publish both seats at every manual decision.
pub fn start_review(
    catalog: &'static Catalog,
    moment: &Moment,
    emit: impl Fn([GameUpdate; 2], bool) + Send + 'static,
) -> Result<Sessions, String> {
    let progress = Shared::default();
    let targets = setup_targets(catalog, moment, Seat::P0);
    let actions = || {
        moment
            .board
            .actions
            .iter()
            .chain(moment.play)
            .chain(&targets)
    };
    if let Some(Action::AdvanceTo { turn, .. }) = actions().last() {
        boards::lock(&progress).until = Some(*turn);
    }
    let actions: Vec<Action> = actions().copied().collect();
    let set_up = SetUp {
        moment,
        actions: &actions,
        view: View::Yours,
        progress: &progress,
        guard: None,
    };
    let prepared = match Position::of(catalog, &moment.board)? {
        Position::Small(table, state) => {
            PreparedMoment::Small(Box::new(set_up.prepared(table, *state)?))
        }
        Position::Large(table, state) => {
            PreparedMoment::Large(Box::new(set_up.prepared(table, *state)?))
        }
    };
    let sessions = Sessions::new(catalog.cards, None, |_| {});
    prepared
        .review(
            &sessions,
            Box::new(move |session, views| {
                let mut p = boards::lock(&progress);
                let live = p.done() && p.failure.is_none();
                p.turn = views[0].turn.number;
                drop(p);
                emit(views.map(|view| GameUpdate { session, view }), live);
            }),
        )
        .map_err(|e| e.to_string())?;
    Ok(sessions)
}

pub fn at_checkpoint(updates: &[GameUpdate; 2], live: bool) -> bool {
    live && updates
        .iter()
        .any(|u| matches!(u.view.status, Status::Deciding { .. } | Status::Over { .. }))
}

pub fn review_position(
    catalog: &'static Catalog,
    moment: &Moment,
) -> Result<([vellum_session::PlayerView; 2], Option<String>), String> {
    use vellum_session::protocol::{GameEvent, Why};

    let (sent, received) = std::sync::mpsc::channel();
    let _sessions = start_review(catalog, moment, move |updates, live| {
        let _ = sent.send((updates, live));
    })?;
    let mut countered = None;
    loop {
        let (updates, live) = received
            .recv_timeout(std::time::Duration::from_secs(5))
            .map_err(|_| "setup never reached a checkpoint".to_owned())?;
        if live {
            let view = &updates[0].view;
            for event in &view.events {
                if let GameEvent::ZoneChange {
                    slot,
                    reason: Why::Counter,
                    ..
                } = *event
                {
                    countered = view
                        .objects
                        .iter()
                        .find(|o| o.slot == slot)
                        .and_then(|o| o.name.clone())
                        .or(countered);
                }
            }
        }
        if at_checkpoint(&updates, live) {
            return Ok((updates.map(|u| u.view), countered));
        }
        if matches!(
            updates[0].view.status,
            Status::Over { .. } | Status::Stopped
        ) {
            return Err("game ended during setup".to_owned());
        }
    }
}

/// Follow the recorded casts only while the game takes them in order. The other seat may
/// take the next legal cast explicitly, by the same decision ID as a click in the game.
pub fn recorded_cast_moves(
    remaining: &mut &'static [Action],
    updates: &[GameUpdate; 2],
) -> [Option<(DecisionId, CandidateIndex)>; 2] {
    if remaining.is_empty() {
        return [None; 2];
    }
    let first = &updates[0].view;
    for event in &first.events {
        if let GameEvent::Cast {
            slot, controller, ..
        } = *event
        {
            let matches = remaining.first().is_some_and(|action| {
                matches!(*action, Action::Cast { player, card, .. }
                    if (player.index() == 0) == (controller == Side::YOU)
                        && named(first, slot, card))
            });
            *remaining = if matches { &remaining[1..] } else { &[] };
        }
    }
    let Some(Action::Cast {
        player,
        card,
        face,
        costs,
    }) = remaining.first().copied()
    else {
        return [None; 2];
    };
    let view = &updates[player.index()].view;
    let Status::Deciding { decision } = &view.status else {
        return [None; 2];
    };
    let mut choices = decision.candidates.iter().enumerate().filter(|(_, c)| {
        matches!(&c.option, Candidate::Cast { slot, face: f, costs: paid, .. }
            if *f == face.get() && paid.iter().copied().eq(costs.indices().map(vellum_engine::card::CastingIx::get)) && named(view, *slot, card))
    });
    let mut moves = [None; 2];
    if let Some((i, _)) = choices.next()
        && choices.next().is_none()
        && let Ok(index) = u16::try_from(i)
    {
        moves[1 - player.index()] = Some((decision.id, CandidateIndex(index)));
    }
    moves
}

fn named(view: &PlayerView, slot: ObjectId, card: &str) -> bool {
    view.objects
        .iter()
        .any(|o| o.slot == slot && o.name.as_deref() == Some(card))
}
