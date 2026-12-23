//! Shortcuts: loops of a human's cards that the session repeats for them, each a
//! `vellum_card::ShortcutDef` from `vellum_cards::SHORTCUTS`, which the app passes to
//! [`crate::Sessions::with_shortcuts`].
//!
//! At each human's priority, the game offers each shortcut whose pieces are in place and whose
//! trial run, on a copy of the game, reaches its outcome ([`Game::shortcut_offers`]). A human
//! proposes one ([`Game::propose`]) with its choices and iterations, as [CR 733.2a] lets the
//! player with priority: "the player with priority may suggest a shortcut by describing a
//! sequence of game choices, for all players". Each other player then answers it
//! ([CR 733.2b]): "Each other player, in turn order starting after the player who suggested the
//! shortcut, may either accept the proposed sequence, or shorten it by naming a place where
//! they will make a game choice that's different than what's been proposed." Every other human
//! is asked, even one who could only pass. An agent that could only pass in the trial's first
//! iteration accepts; one that could do more names the first iteration
//! ([`vellum_search::shortcut::respond`]).
//!
//! The run plays each iteration as real casts, resolutions and answers, with the session
//! answering the proposer's decisions from the shortcut's definition. The other players decide
//! for themselves in the earliest iteration any of them named, and the run stops if one of
//! them does anything but pass there. In every other iteration the session passes their
//! priorities for them, and the events of the iterations after the first are not reported one
//! by one: the view after the run shows their net change once, as the script settles what the
//! events did not describe.
//!
//! [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
//! [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b

use serde_json::json;
use vellum_card::{ShortcutDef, ShortcutOutcome, ShortcutPick};
use vellum_engine::event::{Event, Tagged};
use vellum_engine::{
    Choice, Decision, DecisionKind, Large, LargeCardIx, Opt, Relayout, Scratch, Seat,
};

use super::{At, Boards, Game, Open, OpenDecision, on_board};
use crate::ipc::ProposeRequest;
use crate::protocol::{
    AlternativeView, DecisionId, OptionView, ShortcutOffer, ShortcutResponse, ShortcutRun, Side,
};
use crate::replay::Entry;
use crate::save::{Responded, ShortcutEntry};
use crate::{SessionError, journal};

use vellum_search::shortcut::{self as run, Plan, Progress, Stop, Trial};

/// What a game knows of its shortcuts.
#[derive(Default)]
pub(super) struct Shortcuts {
    /// The shortcuts whose every piece is in some decklist of the game ([`Game::keep_shortcuts`]).
    kept: Vec<&'static ShortcutDef>,
    /// The shortcuts offered at the human's open decision, worked out once for it.
    offers: Option<(DecisionId, Vec<ShortcutOffer>)>,
    /// The run under way, if any.
    running: Option<Running>,
    /// The events of a run's first iteration, which the next view reports, and of the
    /// iterations after it those that end a player's game.
    pub(super) held: Vec<Tagged<Large>>,
    /// Decisions that runs made in a turn, by its number: the session does not report them as
    /// passing the engine's budget of decisions per turn ([`Game::check_stalls`]).
    excused: (u16, u16),
    /// The game log's lines about shortcuts since the last view ([`Game::tell_shortcuts`]).
    told: Vec<Told>,
    /// The lines the latest view reports, as [`Shortcuts::told`] was then.
    shown: Vec<Told>,
    /// The proposal waiting on the humans' answers, if any.
    pub(super) pending: Option<super::proposals::Pending>,
    /// How many proposals have waited on answers: the next one's number.
    pub(super) proposals: u32,
    /// The turn in which each seat's agent last proposed a shortcut, by seat: an agent
    /// proposes at most once a turn.
    pub(super) agent_proposed: [Option<u16>; Seat::MAX],
    /// A test's stand-in for [`vellum_search::shortcut::propose`], if any.
    pub(super) stub: Option<super::proposals::AgentProposals>,
}

/// A line of the game log about shortcuts.
#[derive(Clone, Copy, Debug)]
pub(super) enum Told {
    /// `seat` named iteration `n` as the one where they will choose differently.
    RespondAt { seat: Seat, n: u32 },
    /// `proposer`'s run of the loop of `card` ended after `ran` iterations.
    Loop {
        proposer: Seat,
        card: &'static str,
        ran: u32,
    },
}

/// A run under way.
struct Running {
    /// Its place in [`Shortcuts::kept`].
    shortcut: usize,
    /// The seat that proposed it, whose decisions the run answers.
    proposer: Seat,
    /// The alternative chosen for each of the shortcut's options ([`Plan::picks`]).
    picks: Vec<u8>,
    /// The player the shortcut picks as its opponent, where the proposer chose one.
    opponent: Option<Seat>,
    /// How many iterations it plays; none until the game ends.
    count: Option<u32>,
    /// The iteration, counted from 1, in which the other players decide for themselves: the
    /// earliest any of them named ([CR 733.2b]: "shorten it by naming a place where they will
    /// make a game choice that's different than what's been proposed"). None where every one
    /// accepted.
    ///
    /// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
    live: Option<u32>,
    progress: Progress,
    /// Its entry in the choice log.
    entry: usize,
    /// The turn it began in, and how many decisions that turn had made by then.
    began: (u16, u16),
}

impl Running {
    /// Whether the iteration under way is the one the other players decide in themselves.
    fn live_now(&self) -> bool {
        self.live == Some(self.progress.ran.saturating_add(1))
    }
}

impl Shortcuts {
    /// How many of the decisions made in turn `turn` were made by shortcut runs.
    pub(super) fn excused(&self, turn: u16) -> u16 {
        if self.excused.0 == turn {
            self.excused.1
        } else {
            0
        }
    }

    /// Makes the run that ended since the last view, if one did, the one the views now drawn
    /// report.
    pub(super) fn show_told(&mut self) {
        self.shown = std::mem::take(&mut self.told);
    }

    /// Forgets the events a run held for the next view and the run it would report: the
    /// game went back to before it (an Undo).
    pub(super) fn forget_held(&mut self) {
        self.held.clear();
        self.told.clear();
        self.shown.clear();
    }

    /// The offers at decision `id` as [`OpenDecision::shortcuts`] holds them.
    pub(super) fn offered(&self, id: DecisionId) -> u64 {
        match &self.offers {
            Some((at, offers)) if *at == id => (offers.iter())
                .filter(|o| o.offer < 64)
                .fold(0, |bits, o| bits | 1 << o.offer),
            _ => 0,
        }
    }

    /// Whether a run is under way.
    pub(super) fn running(&self) -> bool {
        self.running.is_some()
    }

    /// Every shortcut kept ([`Game::keep_shortcuts`]).
    pub(super) fn kept_all(&self) -> &[&'static ShortcutDef] {
        &self.kept
    }

    /// The shortcut kept at `index`.
    pub(super) fn kept(&self, index: usize) -> &'static ShortcutDef {
        self.kept[index]
    }
}

impl OpenDecision {
    /// Checks that the human may propose shortcut `offer` from this decision, named `id`.
    pub fn shortcut(self, id: DecisionId, offer: u16) -> Result<(), SessionError> {
        if id != self.id {
            return Err(SessionError::StaleDecision {
                decision: id,
                open: self.id,
            });
        }
        if offer < 64 && self.shortcuts & (1 << offer) != 0 {
            Ok(())
        } else {
            Err(SessionError::NoShortcut { offer })
        }
    }
}

impl Game {
    /// Keeps of `shortcuts` those whose every piece card is in some seat's decklist or sideboard,
    /// as the game starts. Pieces are named cards, so no other game can ever offer one, and a
    /// game that keeps none checks nothing for shortcuts.
    pub fn keep_shortcuts(&mut self, shortcuts: &'static [&'static ShortcutDef]) {
        let table = &self.table;
        let in_some_list = |card: &str| {
            (0..Seat::MAX)
                .filter_map(|seat| Seat::try_new(u8::try_from(seat).ok()?))
                .any(|seat| {
                    (table.deck::<LargeCardIx>(seat).chain(table.sideboard(seat)))
                        .any(|c| table.def(c).name == card)
                })
        };
        self.shortcuts.kept = (shortcuts.iter().copied())
            .filter(|shortcut| shortcut.pieces.iter().all(|&(card, _)| in_some_list(card)))
            .collect();
        self.shortcuts.offers = None;
    }

    /// The shortcuts this game may offer ([`Game::keep_shortcuts`]).
    pub(crate) fn shortcuts(&self) -> &[&'static ShortcutDef] {
        &self.shortcuts.kept
    }

    /// Keeps `kept`, the shortcuts another game of the same decks kept.
    pub(super) fn keep_kept(&mut self, kept: &[&'static ShortcutDef]) {
        self.shortcuts.kept = kept.to_vec();
        self.shortcuts.offers = None;
    }

    /// The shortcuts a human may propose at their open decision `id`, a priority: each kept
    /// shortcut whose pieces are in place and whose trial run, with each option at its
    /// default, reaches its outcome ([`run::trial`]). A shortcut that runs until the game ends
    /// must end it with the proposer winning; one run some number of times must complete two
    /// iterations. Worked out once for each decision.
    pub(super) fn shortcut_offers(&mut self, id: DecisionId) -> Vec<ShortcutOffer> {
        if let Some((at, offers)) = &self.shortcuts.offers
            && *at == id
        {
            return offers.clone();
        }
        let offers = match &self.at {
            At::Human(open, Open::Decision(d))
                if *open == id
                    && d.kind == DecisionKind::Priority
                    && !self.shortcuts.kept.is_empty()
                    && !self.shortcuts.running()
                    && !self.reviewing()
                    && self.human_decides(d.decider) =>
            {
                let d = d.clone();
                (0..self.shortcuts.kept.len())
                    .filter_map(|i| self.offer(i, &d))
                    .collect()
            }
            _ => Vec::new(),
        };
        self.shortcuts.offers = Some((id, offers.clone()));
        offers
    }

    /// The offer of kept shortcut `i` at a human's priority `d`, if they may propose it there:
    /// its trial with every option at its default reaches its outcome. Each other alternative
    /// is tried with the other options at their defaults, which sets whether it works.
    fn offer(&mut self, i: usize, d: &Decision<Large>) -> Option<ShortcutOffer> {
        let shortcut = self.shortcuts.kept[i];
        let me = d.decider;
        let outcome = match shortcut.outcome {
            ShortcutOutcome::Win => ShortcutRun::Win,
            ShortcutOutcome::Times { default, max, .. } => ShortcutRun::Times { default, max },
        };
        if !on_board!(&self.board, b => run::placed(&self.table, &b.state, me, shortcut)) {
            return None;
        }
        let opponents = self.choosable_opponents(me, shortcut);
        let opponent = opponents.first().copied();
        let reaches = |game: &mut Game, picks: &[u8]| {
            (game.try_plan(i, d, Plan { picks, opponent }, trial_count(shortcut)))
                .is_some_and(|trial| trial.reached)
        };
        if !reaches(self, &[]) {
            return None;
        }
        let options = (shortcut.options.iter().enumerate())
            .map(|(o, option)| OptionView {
                label: option.label.to_owned(),
                alternatives: (option.alternatives.iter().enumerate())
                    .map(|(a, alternative)| {
                        let mut picks = vec![0; o + 1];
                        picks[o] = u8::try_from(a).unwrap_or(u8::MAX);
                        AlternativeView {
                            label: alternative.label.to_owned(),
                            works: a == 0 || reaches(self, &picks),
                        }
                    })
                    .collect(),
            })
            .collect();
        let opponents = on_board!(&self.board, b => (opponents.iter())
            .map(|&p| crate::protocol::side_in(&b.state, me, p))
            .collect());
        Some(ShortcutOffer {
            offer: u16::try_from(i).unwrap_or(u16::MAX),
            card: shortcut.card.to_owned(),
            summary: shortcut.summary.to_owned(),
            outcome,
            options,
            opponents,
        })
    }

    /// The opponents `me` may choose among for `shortcut`, in turn order after them, the
    /// first the default: those still in the game, where the shortcut picks an opponent and
    /// `me` has more than one. Empty otherwise, where the shortcut picks the first opponent
    /// the engine offers.
    fn choosable_opponents(&self, me: Seat, shortcut: &ShortcutDef) -> Vec<Seat> {
        let picks_opponent = (shortcut.answers.iter())
            .chain(
                (shortcut.options.iter())
                    .flat_map(|o| o.alternatives)
                    .flat_map(|a| a.answers),
            )
            .any(|a| matches!(a.pick, ShortcutPick::Opponent));
        if !picks_opponent {
            return Vec::new();
        }
        let opponents: Vec<Seat> = on_board!(&self.board, b => (b.state)
            .players_in_turn_order_from(me, b.state.opponents_of(me))
            .collect());
        if opponents.len() > 1 {
            opponents
        } else {
            Vec::new()
        }
    }

    /// The trial of kept shortcut `index` with the choices of `plan`, for `count` iterations,
    /// from the human's priority `d`: on a copy in the game's layout, and again in [`Large`]
    /// where that copy runs out of capacity. None where it runs out of [`Large`]'s too.
    pub(super) fn try_plan(
        &self,
        index: usize,
        d: &Decision<Large>,
        plan: Plan<'_>,
        count: Option<u32>,
    ) -> Option<Trial> {
        let shortcut = self.shortcuts.kept[index];
        let (me, seen) = (d.decider, self.seen);
        on_board!(&self.board, b => {
            let s = &b.state;
            run::trial(&self.table, s, &d.relayout(), me, seen, (shortcut, plan), count, &mut Scratch::new())
                .or_else(|| {
                    // The copy ran out of the capacity of `Small`.
                    let wide: vellum_engine::State<Large> = s.relayout();
                    run::trial(&self.table, &wide, d, me, seen, (shortcut, plan), count, &mut Scratch::new())
                })
        })
    }

    /// Whether the human's open decision offers shortcut `offer`, from the offers its view
    /// listed.
    pub(super) fn offers_shortcut(&self, offer: u16) -> bool {
        matches!((&self.shortcuts.offers, &self.at), (Some((id, offers)), At::Human(open, _))
            if id == open && offers.iter().any(|o| o.offer == offer))
    }

    /// Proposes the shortcut `request` names from the human's open priority, with its picks
    /// and opponent, for `request.count` iterations if the offer lets them choose how many,
    /// from 1 to its most ([CR 733.2a]: "a loop that repeats a specified number of times").
    /// The proposal is tried on a copy of the game with its own choices, and each other player
    /// answers it ([`Game::responses`]). [`Game::next_view`] plays the run on, and the human
    /// decides again where it ends: the game won, the iterations done, or where the run could
    /// go no further, after its last whole iteration. Nothing of a run that stops early is
    /// taken back, though one Undo takes back the whole run.
    ///
    /// # Errors
    ///
    /// [`SessionError::NotDeciding`] where no decision is open, and
    /// [`SessionError::NoShortcut`] where the open decision offers no such shortcut, a pick
    /// or the opponent is not one the offer lists, or the trial with these choices does not
    /// reach the shortcut's outcome.
    ///
    /// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
    pub fn propose(&mut self, request: &ProposeRequest) -> Result<(), SessionError> {
        let offer = request.offer;
        let refused = SessionError::NoShortcut { offer };
        if self.open().is_none() {
            return Err(SessionError::NotDeciding);
        }
        let Some((_, offers)) = &self.shortcuts.offers else {
            return Err(refused);
        };
        let Some(offered) = offers.iter().find(|o| o.offer == offer).cloned() else {
            return Err(refused);
        };
        if !self.offers_shortcut(offer) {
            return Err(refused);
        }
        let picked = |(option, &pick): (&OptionView, &u8)| {
            (option.alternatives.get(usize::from(pick))).is_some_and(|a| a.works)
        };
        if request.picks.len() > offered.options.len()
            || !offered.options.iter().zip(&request.picks).all(picked)
        {
            return Err(refused);
        }
        let opponent = match request.opponent {
            None => offered.opponents.first().copied(),
            Some(side) if offered.opponents.contains(&side) => Some(side),
            Some(_) => return Err(refused),
        };
        let At::Human(_, Open::Decision(d)) = self.at.clone() else {
            return Err(SessionError::NotDeciding);
        };
        let opponent =
            opponent.map(|side| on_board!(&self.board, b => seat_at(&b.state, d.decider, side)));
        let index = usize::from(offer);
        if !self.shortcut_begins(index, &d) {
            return Err(refused);
        }
        let shortcut = self.shortcuts.kept[index];
        let count = match shortcut.outcome {
            ShortcutOutcome::Win => None,
            ShortcutOutcome::Times { max, .. } => Some(request.count.clamp(1, max.max(1))),
        };
        let plan = Plan {
            picks: &request.picks,
            opponent,
        };
        // The offer tried each alternative alone; the proposal's own choices are tried again,
        // and the same trial says which players could respond.
        let trial = (self.try_plan(index, &d, plan, trial_count(shortcut)))
            .filter(|trial| trial.reached)
            .ok_or(refused)?;
        self.put_proposal(
            Proposed {
                index,
                proposer: d.decider,
                picks: request.picks.clone(),
                opponent,
                count,
                responses: Vec::new(),
            },
            trial,
        );
        Ok(())
    }

    /// Whether kept shortcut `index` can take its first step at its proposer's priority `d`.
    pub(super) fn shortcut_begins(&self, index: usize, d: &Decision<Large>) -> bool {
        let shortcut = self.shortcuts.kept[index];
        d.kind == DecisionKind::Priority
            && on_board!(&self.board, b => run::answer(
                &self.table,
                &b.state,
                &d.relayout(),
                shortcut,
                Plan::default(),
                None,
                &mut Progress::default(),
            )
            .is_ok())
    }

    /// The view of the human's open decision drawn again, where a command changed nothing.
    pub(crate) fn redraw(&mut self) -> crate::protocol::PlayerView {
        self.events.clear();
        self.said.clear();
        self.draw()
    }

    /// Starts the run of `proposed` at the proposer's priority `d`, where the game stands,
    /// recording it in the choice log, and takes its first step there. A human's run is one
    /// answer that Undo takes back.
    pub(super) fn start_shortcut(&mut self, d: &Decision<Large>, proposed: Proposed) {
        let Proposed {
            index,
            proposer,
            picks,
            opponent,
            count,
            responses,
        } = proposed;
        let shortcut = self.shortcuts.kept[index];
        if matches!(self.at, At::Human(..)) {
            self.keep_undo_point(false);
        }
        // Each player who named an iteration is told so in the game log.
        self.shortcuts
            .told
            .extend(responses.iter().filter_map(|r| match r.response {
                ShortcutResponse::RespondAt(n) => Some(Told::RespondAt {
                    seat: Seat::try_new(r.seat)?,
                    n,
                }),
                ShortcutResponse::Accept => None,
            }));
        let live = (responses.iter())
            .filter_map(|r| match r.response {
                ShortcutResponse::Accept => None,
                ShortcutResponse::RespondAt(n) => Some(n.max(1)),
            })
            .min();
        self.replay.log.push(Entry::Shortcut(ShortcutEntry {
            picks: picks.clone(),
            opponent: opponent.map(Seat::get),
            responses,
            ..ShortcutEntry::new(proposer.get(), shortcut, count)
        }));
        let turn = self.board.turn().number();
        let decisions = on_board!(&self.board, b => b.state.budgets().decisions);
        self.shortcuts.running = Some(Running {
            shortcut: index,
            proposer,
            picks,
            opponent,
            count,
            live,
            progress: Progress::default(),
            entry: self.replay.log.len() - 1,
            began: (turn, decisions),
        });
        self.shortcuts.offers = None;
        self.passing = [None; Seat::MAX];
        journal::info(
            "session",
            "shortcut started",
            json!({ "session": self.session.0, "card": shortcut.card, "count": count, "live": live }),
        );
        let c =
            (self.shortcut_choice(d)).expect("a shortcut starts where its first step can be taken");
        self.apply_unrecorded(d, c);
        self.at = At::Playing;
    }

    /// The answer the run under way gives decision `d`, if it gives one: the proposer's from
    /// the shortcut's definition, and another player's pass outside the iteration they decide
    /// in. None where the game plays on as usual: the other players decide themselves in that
    /// iteration ([`Running::live`]), and the proposer decides where the run ends, which this
    /// ends.
    pub(super) fn shortcut_choice(&mut self, d: &Decision<Large>) -> Option<Choice> {
        let running = self.shortcuts.running.as_mut()?;
        if d.decider != running.proposer {
            let passes = !running.live_now() && d.kind == DecisionKind::Priority;
            return passes
                .then(|| Choice(0))
                .filter(|&c| d.candidates.option(c) == Some(Opt::Pass));
        }
        let shortcut = self.shortcuts.kept[running.shortcut];
        let ran = running.progress.ran;
        let plan = Plan {
            picks: &running.picks,
            opponent: running.opponent,
        };
        let answer = on_board!(&self.board, b => run::answer(
            &self.table,
            &b.state,
            &d.relayout(),
            shortcut,
            plan,
            running.count,
            &mut running.progress,
        ));
        if running.progress.ran > ran {
            self.quiet_iteration(ran == 0);
        }
        match answer {
            Ok(c) => Some(c),
            Err(Stop::Done | Stop::Failed) => {
                self.end_shortcut();
                None
            }
        }
    }

    /// Holds the events since the last view as an iteration of the run under way ends: all of
    /// them after the `first`, which the next view reports, and of a later one only those
    /// that end a player's game, which the end's view names.
    fn quiet_iteration(&mut self, first: bool) {
        let events = self.board.drain_events();
        if first {
            self.shortcuts.held.extend(events);
        } else {
            let ends =
                |e: &Tagged<Large>| matches!(e.event, Event::Lose { .. } | Event::LeftGame { .. });
            self.shortcuts.held.extend(events.into_iter().filter(ends));
        }
    }

    /// Stops the run under way where a player other than its proposer just took decision `d`
    /// with `c` in the iteration they decide in, if that did anything but pass: from there the
    /// game goes on as usual.
    pub(super) fn shortcut_answered(&mut self, d: &Decision<Large>, c: Choice) {
        let acted = d.kind == DecisionKind::Priority && d.candidates.option(c) != Some(Opt::Pass);
        if acted
            && (self.shortcuts.running.as_ref())
                .is_some_and(|r| d.decider != r.proposer && r.live_now())
        {
            self.end_shortcut();
        }
    }

    /// Ends the run under way, if any: records how many iterations ran, and excuses the
    /// decisions it made from the stall report.
    pub(super) fn end_shortcut(&mut self) {
        let Some(running) = self.shortcuts.running.take() else {
            return;
        };
        let ran = running.progress.ran;
        if let Some(Entry::Shortcut(entry)) = self.replay.log.get_mut(running.entry) {
            entry.ran = ran;
        }
        if ran >= 1 {
            self.quiet_iteration(false);
        }
        let turn = self.board.turn().number();
        let decisions = on_board!(&self.board, b => b.state.budgets().decisions);
        if running.began.0 == turn {
            let made = decisions.saturating_sub(running.began.1);
            self.shortcuts.excused = (turn, self.shortcuts.excused(turn).saturating_add(made));
        }
        self.answered = Some(self.board.stack());
        let shortcut = self.shortcuts.kept[running.shortcut];
        self.shortcuts.told.push(Told::Loop {
            proposer: running.proposer,
            card: shortcut.card,
            ran,
        });
        journal::info(
            "session",
            "shortcut ended",
            json!({ "session": self.session.0, "card": shortcut.card, "ran": ran }),
        );
    }

    /// Adds to `view`, drawn for `viewer`, what it shows of shortcuts: the proposal waiting on
    /// answers, to the seat it asks and to its proposer ([`Game::proposal_status`]), and the
    /// game log's lines since the view before. Those are each player who named an iteration
    /// to answer a proposal, and the run that ended, before the line of a player losing or
    /// winning, which the run brought about.
    pub(super) fn show_shortcuts(&self, viewer: Seat, view: &mut crate::protocol::PlayerView) {
        use crate::protocol::GameEvent;
        if let Some(status) = self.proposal_status(viewer) {
            view.status = status;
        }
        if self.shortcuts.shown.is_empty() {
            return;
        }
        let side = |seat: Seat| on_board!(&self.board, b => crate::protocol::side_in(&b.state, viewer, seat));
        let told = (self.shortcuts.shown.iter()).map(|told| match *told {
            Told::RespondAt { seat, n } => GameEvent::RespondAt {
                player: side(seat),
                iteration: u64::from(n),
            },
            Told::Loop {
                proposer,
                card,
                ran,
            } => GameEvent::Loop {
                player: side(proposer),
                card: card.to_owned(),
                count: u64::from(ran),
            },
        });
        let ends = |e: &GameEvent| matches!(e, GameEvent::Lose { .. } | GameEvent::Win { .. });
        let at = (view.events.iter())
            .position(ends)
            .unwrap_or(view.events.len());
        view.events.splice(at..at, told.collect::<Vec<_>>());
    }

    /// Starts again, in a replay, the run its record has at its proposer's priority `d`, a
    /// human's or an agent's, with the choices and answers it records.
    pub(super) fn replay_shortcut(
        &mut self,
        d: &Decision<Large>,
        entry: &ShortcutEntry,
    ) -> Result<(), SessionError> {
        if d.decider.get() != entry.seat {
            return Err(self.parted("a shortcut from a seat that does not decide"));
        }
        let proposer = d.decider;
        let index = (self.shortcuts.kept.iter().position(|c| entry.is_of(c)))
            .filter(|&i| self.shortcut_begins(i, d))
            .ok_or_else(|| self.parted("a shortcut the game can't start"))?;
        let opponent = match entry.opponent {
            Some(seat) => Some(
                Seat::try_new(seat).ok_or_else(|| self.parted("a shortcut's unknown opponent"))?,
            ),
            None => None,
        };
        self.start_shortcut(
            d,
            Proposed {
                index,
                proposer,
                picks: entry.picks.clone(),
                opponent,
                count: entry.count,
                responses: entry.responses.clone(),
            },
        );
        Ok(())
    }

    /// Applies `c` to `d` as the run under way answers it, which the choice log does not
    /// record: replaying the run's entry answers it again.
    pub(super) fn apply_unrecorded(&mut self, d: &Decision<Large>, c: Choice) {
        self.board.apply(&self.table, c, &mut self.chance);
        self.after_apply(d);
    }
}

/// A proposal, which [`Game::start_shortcut`] runs once every player has answered it.
#[derive(Clone, Debug)]
pub(super) struct Proposed {
    /// The shortcut's place in [`Shortcuts::kept`].
    pub(super) index: usize,
    pub(super) proposer: Seat,
    pub(super) picks: Vec<u8>,
    pub(super) opponent: Option<Seat>,
    pub(super) count: Option<u32>,
    /// Each other player's answer, in turn order after the proposer.
    pub(super) responses: Vec<Responded>,
}

/// How many iterations a trial of `shortcut` plays: until the game ends for a loop that wins,
/// and two for one run some number of times, enough to see that it repeats.
pub(super) fn trial_count(shortcut: &ShortcutDef) -> Option<u32> {
    match shortcut.outcome {
        ShortcutOutcome::Win => None,
        ShortcutOutcome::Times { .. } => Some(2),
    }
}

/// The seat at `side` as `viewer` sees the game `s`: the position `side` after them in turn
/// order among every seated player, as [`crate::protocol::side_in`] counts.
fn seat_at<L: vellum_engine::Layout>(
    s: &vellum_engine::State<L>,
    viewer: Seat,
    side: Side,
) -> Seat {
    (s.players_in_turn_order_from(viewer, s.seated()))
        .nth(side.index())
        .unwrap_or(viewer)
}
