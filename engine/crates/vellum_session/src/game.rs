//! A game between a human seat and an agent, played synchronously: the core a session runs on
//! its thread, and that tests drive directly. It plays on view by view ([`Game::next_view`]):
//! as each step of the turn begins, before each of the agent's decisions, at each of the
//! human's, and at the end, so the human sees the agent's turn as it is played. Under the
//! smart stops the session also halts the human where the engine would pass them by, and
//! answers some of their decisions for them: passing to their own spell or trigger and in
//! combat after their own attack or no blocks, and ordering their triggers.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use vellum_engine::chance::Chance;
use vellum_engine::event::{Event, LossCause, Tagged};
use vellum_engine::rng::SplitMix64;
use vellum_engine::state::{ObjectRef, StackEntry, StackItem};
use vellum_engine::{
    CardTable, Choice, Decision, GameTable, Large, Outcome, PlayerSet, Profile, Relayout, Seat,
    State, observe,
};
use vellum_search::{AgentDecision, Budget, GameAgent};

use crate::ai::{self, AgentMoves};
use crate::perturb::{Deal, Dealt};
use crate::printings::Printings;
use crate::protocol::{CandidateIndex, DecisionId, PlayerView, SessionId, StopsSetting};
use crate::replay::{Entry, FORMAT_VERSION, ReplayFile};
use crate::{HandOver, MatchState, Prepared, SessionError, Sessions, StartGame};

mod boards;
mod checks;
mod edits;
mod handing;
mod inspect;
mod passing;
mod playing;
mod prompts;
mod proposals;
mod replaying;
mod rewind;
mod seats;
mod setup;
mod shortcut;
mod stalls;
mod throwing;
mod undo;
mod views;

use boards::{Boards, Snapshot, on_board};
use passing::PassingOn;
pub use passing::{with_seat_stops, with_stops, with_stops_for};
pub use rewind::{Rewind, RewindTo};
use seats::SeatAgent;
pub use undo::UNDO_POINTS;
use undo::{BeforeCast, UndoPoint};

/// The human's open decision, as a session records it: the one place an answer is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenDecision {
    id: DecisionId,
    /// The seat that answers it: none where either seat answers its own (a review game,
    /// [`Game::review`]).
    decider: Option<Seat>,
    candidates: usize,
    /// The human may take back the cast it is part of ([`Game::cancel`]).
    cancellable: bool,
    /// The human may take back their latest answer ([`Game::undo`]).
    undoable: bool,
    /// The human may pass on to their next stop ([`Game::pass_on`]).
    passes_on: bool,
    /// The shortcuts the human may propose, one bit for each offer's number below 64
    /// ([`Game::propose`]).
    shortcuts: u64,
    /// The shortcut proposal waiting on answers, if one is ([`Game::respond_shortcut`]).
    proposal: Option<proposals::OpenProposal>,
}

impl OpenDecision {
    fn new(id: DecisionId, open: &Open, cancellable: bool, undoable: bool) -> OpenDecision {
        OpenDecision {
            passes_on: false,
            shortcuts: 0,
            proposal: None,
            decider: None,
            id,
            candidates: match open {
                Open::Decision(d) => d.len(),
                Open::Halt => 1,
                Open::Proposal(_) => 0,
            },
            cancellable,
            undoable,
        }
    }

    pub fn id(self) -> DecisionId {
        self.id
    }

    /// The seat that answers this decision: none where any seat answers its own (a review
    /// game's).
    pub fn decider(self) -> Option<Seat> {
        self.decider
    }

    /// Checks that a command from `seat` may act on this decision: `seat` decides it. Every
    /// other check is the command's own ([`OpenDecision::answer`] and the rest).
    pub fn by(self, seat: Seat) -> Result<OpenDecision, SessionError> {
        match self.decider {
            Some(decider) if decider != seat => Err(SessionError::NotYourDecision {
                seat: seat.get(),
                decider: decider.get(),
            }),
            _ => Ok(self),
        }
    }

    /// Checks that the cast this decision, named `id`, is part of can be taken back.
    pub fn cancel(self, id: DecisionId) -> Result<(), SessionError> {
        if id != self.id {
            return Err(SessionError::StaleDecision {
                decision: id,
                open: self.id,
            });
        }
        if self.cancellable {
            Ok(())
        } else {
            Err(SessionError::NotCancellable)
        }
    }

    /// Checks that the human may take back their latest answer from this decision, named `id`.
    pub fn undo(self, id: DecisionId) -> Result<(), SessionError> {
        if id != self.id {
            return Err(SessionError::StaleDecision {
                decision: id,
                open: self.id,
            });
        }
        if self.undoable {
            Ok(())
        } else {
            Err(SessionError::NothingToUndo)
        }
    }

    /// Checks that the human may pass on to their next stop from this decision, named `id`,
    /// and returns the pass that begins it: a priority's first candidate.
    pub fn pass_on(self, id: DecisionId) -> Result<Answer, SessionError> {
        if id != self.id {
            return Err(SessionError::StaleDecision {
                decision: id,
                open: self.id,
            });
        }
        if self.passes_on {
            Ok(Answer {
                id,
                choice: Choice(0),
                continuation: false,
            })
        } else {
            Err(SessionError::NoPassOn)
        }
    }

    /// Checks that `index` answers this decision, named `id`.
    pub fn answer(self, id: DecisionId, index: CandidateIndex) -> Result<Answer, SessionError> {
        if id != self.id {
            return Err(SessionError::StaleDecision {
                decision: id,
                open: self.id,
            });
        }
        if usize::from(index.0) >= self.candidates {
            return Err(SessionError::NoSuchCandidate {
                index,
                candidates: self.candidates,
            });
        }
        Ok(Answer {
            id,
            choice: Choice(index.0),
            continuation: false,
        })
    }
}

/// A checked answer to an open decision, which only [`OpenDecision::answer`] makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    id: DecisionId,
    choice: Choice,
    continuation: bool,
}

impl Answer {
    /// Joins a follow-up the client answers for the player to the preceding choice for Undo.
    #[must_use]
    pub fn as_continuation(mut self) -> Self {
        self.continuation = true;
        self
    }
}

#[derive(Clone, Copy)]
enum ChoiceOrigin {
    Explicit,
    Continuation,
    Auto,
}

/// What the human must answer.
// One lives in a game at a time; it is cloned once per decision, never in a hot loop.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
enum Open {
    /// The engine's decision, in [`Large`] whatever the game's layout: the session keeps the
    /// game's decisions, stacks and events so, and the slots keep their numbers in either.
    Decision(Decision<Large>),
    /// A halt ([`Game::halts`]): the session stops the human where the engine passes their
    /// priority for them, and they go on with its one candidate.
    Halt,
    /// Another player's shortcut proposal, which this human seat answers
    /// ([`Game::respond_shortcut`]). It has no candidates: no answer by index takes it.
    Proposal(Seat),
}

/// Where a game stands between views.
#[derive(Clone, Debug)]
enum At {
    /// The game plays on from here without the human: before the first view, after an
    /// answer, or as a step begins.
    Playing,
    /// The agent makes this decision next.
    Agent(Decision<Large>),
    /// The human's open decision.
    Human(DecisionId, Open),
    /// The game is over; `cause`, why the loser lost, once a view has seen its
    /// [`Event::Lose`] (or the human conceded, [`Game::concede`]), and `hurt_by`, what dealt
    /// them the damage that last lowered their life ([`Game::hurt_by`]).
    Over {
        outcome: Outcome,
        cause: Option<LossCause<Large>>,
        hurt_by: Option<ObjectRef<Large>>,
    },
    /// Stopped by the stop flag before the agent's decision.
    Stopped,
}

/// A game in progress.
pub struct Game {
    table: GameTable,
    board: Boards,
    /// The seat whose views [`Game::next_view`] draws: the first human seat's, or the first
    /// seat's in a game every seat of which an agent plays.
    viewer: Seat,
    /// The seats humans play, distinct, `viewer` first if any ([`StartGame::humans`]): each
    /// answers its own decisions. Empty in a game every seat of which an agent plays, which
    /// `viewer` only watches.
    humans: Vec<Seat>,
    /// The human seats whose decisions the champion agent answers ([`Game::hand_to_agent`]).
    handed: PlayerSet,
    session: SessionId,
    /// The agent of each seat no human answers for, in seat order: each AI seat's, and the
    /// champion of each human seat that has been handed to it ([`Game::hand_to_agent`]).
    agents: Vec<SeatAgent>,
    scripted_opening: Option<bool>,
    /// The search budget used when creating or reseeding agents.
    budget: Budget,
    /// The agents' latest decisions and their searches ([`crate::ai`]).
    moves: AgentMoves,
    /// An agent answering the human's decisions in their place, if any.
    stand_in: Option<Box<dyn GameAgent + Send>>,
    /// The index among the stand-in's own of the next decision it answers.
    stand_in_next: AgentDecision,
    /// When the stand-in hands the human's decisions back to them, if ever.
    hand_over: Option<HandOver>,
    review: Option<crate::ReviewViews>,
    /// Where the other seat's view of each update goes, if anywhere ([`Game::watch_across`]).
    across: Option<crate::AcrossViews>,
    /// Where the view of each update of each human seat after `viewer` goes, if anywhere
    /// ([`Game::watch_seats`]).
    seat_views: Option<crate::SeatViews>,
    at: At,
    /// The turn and step the latest view began, or the game's first.
    seen: vellum_engine::StepPosition,
    /// The stack as it was once the human's latest answer was applied, if they answered in
    /// this step: what they know of it ([`Game::own_top`]). With no answer yet in this step,
    /// they knew it empty, as every step begins
    /// ([CR 500.2](https://yawgatog.com/resources/magic-rules/#R5002): "A phase or step in
    /// which players receive priority ends when the stack is empty and all players pass in
    /// succession").
    answered: Option<Vec<StackEntry<Large>>>,
    /// Optional triggered ability "you may" answers already decided at target time: each
    /// entry's stack index, item, and whether the player accepted (`true`) or declined (`false`).
    may_answers: Vec<(usize, StackItem<Large>, bool)>,
    seq: u32,
    /// Each human seat's priority stops, by seat ([`Game::stops_of`]).
    stops: [StopsSetting; Seat::MAX],
    replay: ReplayFile,
    /// Set from another thread to stop the agent at its next decision.
    stop: Arc<AtomicBool>,
    /// What each seat's screen last showed, which its next script starts from.
    screens: [crate::script::Screen; Seat::MAX],
    /// The engine's stack as its events have told it, each entry by the name both seats'
    /// scripts call it.
    names: crate::script::Names,
    /// The engine's events the latest view reported, each with its tag.
    events: Vec<Tagged<Large>>,
    /// What each of `events` came from, in step with them.
    said: Vec<crate::script::Said>,
    /// Faces of cards revealed for a free mulligan since the last view, captured before the
    /// shuffle rebinds library slots.
    pending_revealed: Vec<(crate::protocol::ObjectId, String, Option<String>)>,
    /// The revealed faces belonging to `events`, kept so both seats' views read the same faces.
    revealed: Vec<(crate::protocol::ObjectId, String, Option<String>)>,
    /// The events of the paused resolution the latest view was in, which it reported: the
    /// body executes them again as it goes on (architecture §7.3).
    paused: Vec<Tagged<Large>>,
    /// For each player, the source of the damage that last lowered their life, if damage
    /// rather than a loss of life did, among the events the views reported: what the end
    /// names when a player's life reaches 0.
    hurt_by: [Option<ObjectRef<Large>>; Seat::MAX],
    /// Why each player who has left the game left it, among the events the views reported
    /// (a game of more than two).
    departed: [Option<crate::protocol::LossReason>; Seat::MAX],
    /// The turn number and slots of cards that entered exile during that turn, for the
    /// inspector's "Entered Exile this turn." line.
    exiled_this_turn: (u16, Vec<crate::protocol::ObjectId>),
    /// Where the human's cast in progress began, while it can be taken back.
    before_cast: Option<BeforeCast>,
    /// The positions the human may go back to, one per answer, the latest last
    /// ([`Game::undo`]), at most [`UNDO_POINTS`].
    undo: VecDeque<UndoPoint>,
    /// How many undo points were dropped, the oldest first, to keep within [`UNDO_POINTS`].
    undo_dropped: usize,
    /// Each human seat's pass on to their next stop, by seat, while it lasts.
    passing: [Option<PassingOn>; Seat::MAX],
    /// Where the human's open decision passes on to, if it can ([`Game::pass_on`]).
    passes_on: Option<vellum_engine::StepTarget>,
    /// The coin flip's winner, who chooses who takes the first turn
    /// ([CR 103.1](https://yawgatog.com/resources/magic-rules/#R1031)), in a game begun by one.
    flip_winner: Option<Seat>,
    /// What the game's random events produced since it was last logged, and while a replay
    /// plays, what its record says they produced ([`vellum_engine::chance`]).
    chance: Chance,
    /// The cards thrown, for the scripts, and the human's own release ([`throwing`]).
    throws: throwing::Throws,
    /// The state of the human's open prompt, where the session holds its shape's, with the
    /// decision it is for: made as that decision's view is drawn and changed by clicks.
    prompt: Option<(DecisionId, crate::prompt::Held)>,
    /// The picks still to make of the prompt the human's latest click answered.
    run: Option<crate::prompt::Run>,
    /// Which printing each visible card shows, in a game whose deck has several
    /// ([`crate::printings`]).
    printings: Printings,
    /// The shortcuts the game may offer, and the run of one under way ([`shortcut`]).
    shortcuts: shortcut::Shortcuts,
}

impl Game {
    /// Sets up game `session`; [`Game::next_view`] plays it.
    pub fn new(
        cards: &'static CardTable,
        start: &StartGame,
        session: SessionId,
    ) -> Result<Game, SessionError> {
        Self::with_budget(cards, start, session, Budget::DEFAULT)
    }

    /// Deals the playing game of a match after its lists and session ID are committed.
    /// The opening uses the resolved seed, which may have been selected by Fair deal.
    pub fn for_match(
        cards: &'static CardTable,
        state: &MatchState,
        budget: Budget,
    ) -> Result<Game, SessionError> {
        if state.phase != vellum_protocol::match_play::MatchPhase::Playing {
            return Err(Sessions::match_unavailable());
        }
        let mut game = Self::with_budget(cards, &state.game_start(), state.game, budget)?;
        if let Some(chooser) = state.next_chooser() {
            game.replay.carried_chooser = true;
            game.set_flip_winner(chooser);
        }
        Ok(game)
    }

    /// Sets up a game with the search budget chosen by its caller.
    pub fn with_budget(
        cards: &'static CardTable,
        start: &StartGame,
        session: SessionId,
        budget: Budget,
    ) -> Result<Game, SessionError> {
        let replay = ReplayFile::dealt(start);
        let (table, state) = replay.setup(cards)?;
        crate::replay::refuse_unmarked(&table)?;
        // Each agent draws from its own stream, apart from the game's: the seed's stream gives
        // one value to each AI seat in seat order, so the agent of a game of two draws from
        // the stream's first.
        let mut seeds = SplitMix64::new(start.seed);
        let agents = (start.agents.iter())
            .map(|(seat, name)| {
                Ok((
                    *seat,
                    ai::seat_agent(name, &table, seeds.next_u64(), budget, start.decks.len())?,
                ))
            })
            .collect::<Result<Vec<_>, SessionError>>()?;
        let mut game = Game::assemble(
            table,
            &state,
            replay,
            &start.humans,
            session,
            agents,
            budget,
        );
        game.replay.chooser = game.flip_winner.map(Seat::get);
        game.printings = Printings::dealt(start.seed, &start.decks);
        Ok(game)
    }

    /// Sets up game `session` from a prepared position. Its replay file holds no decks or
    /// agent, so nothing can replay it.
    pub fn prepared<L: Deal>(prepared: Prepared<L>, session: SessionId) -> Game {
        let Prepared {
            table,
            mut state,
            human,
            stops,
            agents,
            stand_in,
            hand_over,
            scripted,
            rolls,
        } = prepared;
        let base = if scripted {
            Profile {
                hides_pointless: PlayerSet::NOBODY,
                group_picks: PlayerSet::NOBODY,
                passes_identical_triggers: PlayerSet::NOBODY,
                ..Profile::SMART
            }
        } else {
            Profile::SMART
        };
        state.set_profile(with_stops(base, stops, human));
        let replay = ReplayFile {
            match_game: None,
            format_version: FORMAT_VERSION,
            legacy_waterbend: false,
            legacy_waterbend_mana: false,
            seed: 0,
            format: vellum_engine::Format::CONSTRUCTED,
            mode_id: vellum_protocol::CONSTRUCTED_MODE.to_owned(),
            modules: Vec::new(),
            decks: Vec::new(),
            sideboards: Vec::new(),
            supplements: Vec::new(),
            humans: vec![human.get()],
            agents: Vec::new(),
            stops,
            chooser: None,
            carried_chooser: false,
            from: None,
            log: Vec::new(),
            commit: None,
            stalls: Vec::new(),
            setup: Vec::new(),
            edited: false,
            ended: false,
            ante: table.for_ante(),
        };
        let shares_zones = state.shares_zones();
        let dealt = L::dealt(Box::new(state));
        let mut game = Game::assemble(
            table,
            &dealt,
            replay,
            &[human],
            session,
            agents,
            Budget::DEFAULT,
        );
        game.stand_in = Some(stand_in);
        game.hand_over = hand_over;
        game.chance = std::mem::take(&mut game.chance).with_rolls(&rolls);
        if shares_zones {
            game.printings = Printings::shared_deck();
        }
        game
    }

    /// Hands the human's decisions back to them from the stand-in once `hand_over` says so
    /// ([`Prepared::hand_over`](crate::Prepared::hand_over)).
    pub(crate) fn hand_over_when(&mut self, hand_over: HandOver) {
        self.hand_over = Some(hand_over);
    }

    /// After setup, let either seat answer its own decisions and publish both views.
    pub(crate) fn review(&mut self, emit: crate::ReviewViews) {
        self.review = Some(emit);
    }

    fn reviewing(&self) -> bool {
        self.review.is_some() && self.hand_over.as_ref().is_none_or(|ready| ready())
    }

    pub(crate) fn publish_review(&mut self, first: &PlayerView) {
        if self.review.is_none() {
            return;
        }
        let second = self.opponent_view();
        if let Some(emit) = &self.review {
            emit(self.session, [first.clone(), second]);
        }
    }

    /// Draws the other seat's view of every update the human is sent, with its script, and
    /// sends it to `emit` just before the human's: what a recording of the game as the seat
    /// across the table sees it reads. The game plays as it would without it.
    pub(crate) fn watch_across(&mut self, emit: crate::AcrossViews) {
        self.across = Some(emit);
    }

    fn assemble(
        table: GameTable,
        state: &Dealt,
        replay: ReplayFile,
        humans: &[Seat],
        session: SessionId,
        agents: Vec<(Seat, Box<dyn GameAgent + Send>)>,
        budget: Budget,
    ) -> Game {
        let (flip_winner, seen) = state.opening();
        let agents = (agents.into_iter())
            .map(|(seat, agent)| SeatAgent {
                seat,
                agent,
                next: AgentDecision(0),
            })
            .collect();
        Game {
            seen,
            answered: None,
            may_answers: Vec::new(),
            stops: [replay.stops; Seat::MAX],
            table,
            board: Boards::dealt(state),
            viewer: humans.first().copied().unwrap_or(Seat::P0),
            humans: humans.to_vec(),
            handed: PlayerSet::NOBODY,
            session,
            agents,
            scripted_opening: None,
            budget,
            moves: AgentMoves::default(),
            stand_in: None,
            stand_in_next: AgentDecision(0),
            hand_over: None,
            review: None,
            across: None,
            seat_views: None,
            at: At::Playing,
            seq: 0,
            replay,
            stop: Arc::default(),
            screens: Default::default(),
            names: crate::script::Names::default(),
            events: Vec::new(),
            said: Vec::new(),
            pending_revealed: Vec::new(),
            revealed: Vec::new(),
            paused: Vec::new(),
            hurt_by: [None; Seat::MAX],
            departed: [None; Seat::MAX],
            exiled_this_turn: (0, Vec::new()),
            before_cast: None,
            undo: VecDeque::new(),
            undo_dropped: 0,
            passing: [None; Seat::MAX],
            passes_on: None,
            flip_winner,
            chance: Chance::default(),
            throws: throwing::Throws::default(),
            prompt: None,
            run: None,
            printings: Printings::default(),
            shortcuts: shortcut::Shortcuts::default(),
        }
    }

    /// The next view as the game plays on to the human's next decision or the end: as a step
    /// of the turn begins, before each of the agent's decisions, at the human's decision, and
    /// at the end. None while the human's decision is open, until they answer it, and once
    /// the end was shown. With the stop flag set, the agent's next decision is not made: the
    /// game shows that it stopped.
    pub fn next_view(&mut self) -> Option<PlayerView> {
        if let Some(view) = self.agent_proposal_view() {
            return Some(view);
        }
        match &self.at {
            At::Human(..) | At::Over { .. } | At::Stopped => return None,
            At::Agent(_) | At::Playing if self.stop.load(Ordering::Relaxed) => {
                self.at = At::Stopped;
            }
            At::Agent(d) => {
                let opening = self.scripted_opening.and_then(|concede| {
                    d.candidates
                        .options()
                        .enumerate()
                        .find_map(|(index, option)| match option {
                            vellum_engine::Opt::Keep => Some((index, concede)),
                            vellum_engine::Opt::Play => Some((index, false)),
                            _ => None,
                        })
                });
                if let Some((index, concede)) = opening {
                    if concede {
                        return self.concede_playing_seat(d.decider);
                    }
                    self.agent_decides(Choice::at(index));
                    self.play_on(false);
                    return Some(self.view());
                }
                let started = Instant::now();
                let kind = d.kind.into();
                let (c, candidates) = on_board!(&mut self.board, b => {
                    let obs = observe(&b.state, &self.table, &mut b.scratch, d.decider);
                    let d = d.relayout();
                    let labels = crate::protocol::candidate_labels(&self.table, obs, &d)
                        .iter()
                        .map(|label| crate::ai::english().format(label))
                        .collect();
                    let stop = Some(Arc::clone(&self.stop));
                    let agent = (self.agents.iter_mut())
                        .find(|a| a.seat == d.decider)
                        .expect("an agent plays each seat the human does not");
                    let next = agent.next;
                    let agent = &mut agent.agent;
                    let c = vellum_search::stop::while_stoppable(stop, || {
                        agent.choose(obs, &d, next)
                    });
                    (c, labels)
                });
                // A search stopped part way returns a move that depends on when it stopped,
                // which a replay could not find again, so the game stops without playing it.
                if self.stop.load(Ordering::Relaxed) {
                    self.at = At::Stopped;
                    return Some(self.view());
                }
                self.note_agent_move(d.decider, kind, candidates, c, started);
                self.agent_decides(c);
                self.play_on(false);
            }
            At::Playing => self.play_on(false),
        }
        Some(self.view())
    }

    /// The human's open decision, if any.
    pub fn open(&self) -> Option<OpenDecision> {
        match &self.at {
            At::Human(id, open) => Some(OpenDecision {
                decider: (!self.reviewing()).then(|| self.open_seat(open)),
                passes_on: self.passes_on.is_some(),
                shortcuts: self.shortcuts.offered(*id),
                proposal: self.shortcuts.open_proposal(),
                ..OpenDecision::new(*id, open, self.cancellable(), self.undoable())
            }),
            _ => None,
        }
    }

    pub(crate) fn script_opening(&mut self, concede: bool) {
        self.scripted_opening = Some(concede);
    }

    fn agent_decides(&mut self, c: Choice) {
        let At::Agent(d) = self.at.clone() else {
            unreachable!("the agent decides at its decision");
        };
        self.apply(&d, c, ChoiceOrigin::Explicit);
        let agent = self.agent_mut(d.decider);
        agent.next = agent.next.next();
        self.at = At::Playing;
    }

    /// Applies an answer to the human's open decision; [`Game::next_view`] plays on from it.
    /// A client's follow-up joins the answer before it only while a cast is in progress.
    pub fn choose(&mut self, answer: Answer) {
        crate::fault::note_answer();
        self.answer_as(answer, answer.continuation && self.casting());
    }

    /// Applies `answer` to the human's open decision, as a `continuation` of their answer
    /// before it or as one of its own: a recorded answer, or a later pick of a prompt's run.
    fn answer_as(&mut self, answer: Answer, continuation: bool) {
        let At::Human(id, open) = self.at.clone() else {
            panic!("an answer is checked against the open decision");
        };
        debug_assert_eq!(id, answer.id, "an answer names the open decision");
        self.keep_undo_point(continuation);
        match open {
            Open::Decision(d) => {
                let before = Self::starts_cast(&d, answer.choice).then(|| BeforeCast {
                    state: self.undo.back().expect("a point just kept").state.clone(),
                    at: self.at.clone(),
                    answered: self.answered.clone(),
                    log: self.replay.log.len(),
                    stops: self.stops,
                    undo: self.undo_depth() - 1,
                    printings: self.printings.clone(),
                });
                let origin = if continuation {
                    ChoiceOrigin::Continuation
                } else {
                    ChoiceOrigin::Explicit
                };
                let logged = self.replay.log.len();
                self.apply(&d, answer.choice, origin);
                crate::fault::after_answer(&self.replay.log[logged]);
                if let Some(before) = before {
                    self.before_cast = Some(before);
                    if !self.casting() {
                        self.before_cast = None;
                    }
                }
            }
            Open::Halt => self.replay.log.push(Entry::Halt),
            Open::Proposal(_) => unreachable!("a proposal has no candidate to answer it with"),
        }
        self.answered = Some(self.board.stack());
        self.at = At::Playing;
    }

    /// Answers the human's open decision as the stand-in would, if there is one
    /// ([`Game::set_stand_in`]) and a decision is open; it goes on from a halt. Returns
    /// whether it answered.
    pub fn answer_by_stand_in(&mut self) -> bool {
        if self.hand_over.as_ref().is_some_and(|h| h()) {
            self.stand_in = None;
            self.hand_over = None;
        }
        let At::Human(id, open) = self.at.clone() else {
            return false;
        };
        if self.stand_in.is_none() {
            return false;
        }
        if let Open::Proposal(seat) = open {
            self.stand_in_responds(seat);
            return true;
        }
        let Some(mut stand_in) = self.stand_in.take() else {
            return false;
        };
        let next = self.stand_in_next.take();
        let choice = self.answer_for_human(&open, &mut *stand_in, next);
        self.stand_in = Some(stand_in);
        if self.stop.load(Ordering::Relaxed) {
            self.at = At::Stopped;
            return false;
        }
        self.choose(Answer {
            id,
            choice,
            continuation: false,
        });
        true
    }

    /// A flag that, once set, stops the game before the agent's next decision, or during it,
    /// when the agent's search ends early and its move is discarded (`vellum_search::stop`): the
    /// game in progress returns a stopped view, and no decision opens again. A session sets it when it
    /// is dropped, so an abandoned game stops thinking.
    pub fn stop_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.stop)
    }

    /// Whether the game's stop flag has been set.
    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// The session this game is.
    pub fn session(&self) -> SessionId {
        self.session
    }

    /// The record of the game so far.
    pub fn replay(&self) -> &ReplayFile {
        &self.replay
    }

    /// Records that the game has ended for the human ([`ReplayFile::ended`]), so that no
    /// later launch resumes its save.
    pub(crate) fn mark_ended(&mut self) {
        self.replay.ended = true;
    }

    pub(crate) fn link_match(&mut self, link: crate::replay::MatchGame) {
        self.replay.match_game = Some(link);
    }

    /// Records that the build at `commit` writes the game's replay from here on.
    pub(crate) fn set_commit(&mut self, commit: String) {
        self.replay.commit = Some(commit);
    }

    /// The game itself, for tests, while it is in [`Small`].
    ///
    /// # Panics
    ///
    /// If the game has been widened ([`Game::large`]).
    pub fn state(&self) -> &State {
        match &self.board {
            Boards::Small(b) => &b.state,
            Boards::Large(_) => panic!("the game has been widened into Large"),
        }
    }

    /// The game itself, for tests, once it has been widened into [`Large`].
    pub fn large(&self) -> Option<&State<Large>> {
        match &self.board {
            Boards::Small(_) => None,
            Boards::Large(b) => Some(&b.state),
        }
    }

    pub fn table(&self) -> &GameTable {
        &self.table
    }

    /// A hash of the game's position ([`State::canonical_hash`]), the same in either layout: a
    /// caller that sees it and the choice log unchanged knows the game has not moved.
    pub fn state_hash(&self) -> u64 {
        match &self.board {
            Boards::Small(b) => b.state.canonical_hash(),
            Boards::Large(b) => b.state.canonical_hash(),
        }
    }

    /// The engine's events the latest view reported, for tests.
    pub fn events(&self) -> Vec<Event<Large>> {
        self.events.iter().map(|e| e.event.clone()).collect()
    }

    fn decision_id(&self) -> DecisionId {
        DecisionId {
            session: self.session,
            seq: self.seq,
        }
    }
}
