//! Shortcuts: loops of the human's cards that the session repeats for them, each a
//! `vellum_card::ShortcutDef` from `vellum_cards::SHORTCUTS`, which the app passes to
//! [`crate::Sessions::with_shortcuts`].
//!
//! At each of the human's priorities, the game offers each shortcut whose pieces are in place and
//! whose trial run, on a copy of the game, reaches its outcome ([`Game::shortcut_offers`]). A run
//! the human starts ([`Game::shortcut`]) plays each iteration as real casts, resolutions and
//! answers, with the session answering the human's decisions from the shortcut's definition. The
//! agent decides as usual through the first iteration, and the run stops if it does anything
//! but pass. After that, the session passes the agent's priorities for it, and the events of
//! those iterations are not reported one by one: the view after the run shows their net change
//! once, as the script settles what the events did not describe.

use serde_json::json;
use vellum_card::{ShortcutDef, ShortcutOutcome};
use vellum_engine::event::{Event, Tagged};
use vellum_engine::{
    Choice, Decision, DecisionKind, Large, LargeCardIx, Opt, Relayout, Scratch, Seat,
};

use super::{At, Boards, Game, Open, OpenDecision, on_board};
use crate::protocol::{AlternativeView, DecisionId, OptionView, ShortcutOffer, ShortcutRun};
use crate::replay::Entry;
use crate::save::ShortcutEntry;
use crate::{SessionError, journal};

use vellum_search::shortcut::{self as run, Progress, Stop};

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
    /// The card of the run that ended since the last view, and how many iterations it ran:
    /// the game log's line for it ([`Shortcuts::take_told`]).
    told: Option<(&'static str, u32)>,
    /// The run the latest view reports the end of, as [`Shortcuts::told`] was then.
    shown: Option<(&'static str, u32)>,
}

/// A run under way.
struct Running {
    /// Its place in [`Shortcuts::kept`].
    shortcut: usize,
    /// How many iterations it plays; none until the game ends.
    count: Option<u32>,
    progress: Progress,
    /// Its entry in the choice log.
    entry: usize,
    /// The turn it began in, and how many decisions that turn had made by then.
    began: (u16, u16),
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
        self.shown = self.told.take();
    }

    /// Forgets the events a run held for the next view and the run it would report: the
    /// game went back to before it (an Undo).
    pub(super) fn forget_held(&mut self) {
        self.held.clear();
        self.told = None;
        self.shown = None;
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
}

impl OpenDecision {
    /// Checks that the human may start shortcut `offer` from this decision, named `id`.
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

    /// The shortcuts the human may start at their open decision `id`, a priority: each
    /// kept shortcut whose pieces are in place and whose trial run reaches its outcome
    /// ([`run::trial`]). A shortcut that runs until the game ends must end it with the human
    /// winning; one the human runs some number of times must complete two iterations. Worked
    /// out once for each decision.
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
                    // A shortcut's run passes for the opponents, so it is offered only to the
                    // game's one human.
                    && self.humans == [d.decider] =>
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

    /// The offer of kept shortcut `i` at the human's priority `d`, if they may start it there.
    fn offer(&mut self, i: usize, d: &Decision<Large>) -> Option<ShortcutOffer> {
        let shortcut = self.shortcuts.kept[i];
        let (human, seen) = (d.decider, self.seen);
        let (count, outcome) = match shortcut.outcome {
            ShortcutOutcome::Win => (None, ShortcutRun::Win),
            ShortcutOutcome::Times { default, max, .. } => {
                (Some(2), ShortcutRun::Times { default, max })
            }
        };
        let reaches = on_board!(&self.board, b => {
            let s = &b.state;
            run::placed(&self.table, s, human, shortcut)
                && run::trial(&self.table, s, &d.relayout(), human, seen, shortcut, count, &mut Scratch::new())
                    .unwrap_or_else(|| {
                        // The copy ran out of the capacity of `Small`.
                        let wide: vellum_engine::State<Large> = s.relayout();
                        run::trial(&self.table, &wide, d, human, seen, shortcut, count, &mut Scratch::new())
                            .unwrap_or(false)
                    })
        });
        reaches.then(|| ShortcutOffer {
            offer: u16::try_from(i).unwrap_or(u16::MAX),
            card: shortcut.card.to_owned(),
            summary: shortcut.summary.to_owned(),
            outcome,
            options: (shortcut.options.iter())
                .map(|option| OptionView {
                    label: option.label.to_owned(),
                    alternatives: (option.alternatives.iter())
                        .map(|alternative| AlternativeView {
                            label: alternative.label.to_owned(),
                            works: true,
                        })
                        .collect(),
                })
                .collect(),
            // A shortcut is offered only in a game whose one human faces the agents, and its
            // run passes for every opponent, so the proposer chooses none.
            opponents: Vec::new(),
        })
    }

    /// Whether the human's open decision offers shortcut `offer`, from the offers its view
    /// listed.
    pub(super) fn offers_shortcut(&self, offer: u16) -> bool {
        matches!((&self.shortcuts.offers, &self.at), (Some((id, offers)), At::Human(open, _))
            if id == open && offers.iter().any(|o| o.offer == offer))
    }

    /// Starts the shortcut `offer` of the human's open priority, for `count` iterations
    /// if the offer lets them choose how many, from 1 to its most. [`Game::next_view`] plays
    /// the run on, and the human decides again where it ends: the game won, the iterations
    /// done, or where the run could go no further, after its last whole iteration. Nothing of
    /// a run that stops early is taken back, though one Undo takes back the whole run.
    ///
    /// # Errors
    ///
    /// [`SessionError::NotDeciding`] or [`SessionError::NoShortcut`] where the open decision
    /// offers no such shortcut.
    pub fn shortcut(&mut self, offer: u16, count: u32) -> Result<(), SessionError> {
        if self.open().is_none() {
            return Err(SessionError::NotDeciding);
        }
        if !self.offers_shortcut(offer) {
            return Err(SessionError::NoShortcut { offer });
        }
        let index = usize::from(offer);
        if !self.shortcut_begins(index) {
            return Err(SessionError::NoShortcut { offer });
        }
        let count = match self.shortcuts.kept[index].outcome {
            ShortcutOutcome::Win => None,
            ShortcutOutcome::Times { max, .. } => Some(count.clamp(1, max.max(1))),
        };
        self.start_shortcut(index, count);
        Ok(())
    }

    /// Whether kept shortcut `index` can take its first step at the human's open priority.
    fn shortcut_begins(&self, index: usize) -> bool {
        let At::Human(_, Open::Decision(d)) = &self.at else {
            return false;
        };
        let shortcut = self.shortcuts.kept[index];
        d.kind == DecisionKind::Priority
            && on_board!(&self.board, b => run::answer(
                &self.table,
                &b.state,
                &d.relayout(),
                shortcut,
                &[],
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

    /// Starts a run of kept shortcut `index` for `count` iterations at the human's open priority,
    /// recording it in the choice log, and takes its first step there.
    fn start_shortcut(&mut self, index: usize, count: Option<u32>) {
        let At::Human(_, Open::Decision(d)) = self.at.clone() else {
            unreachable!("a shortcut starts at the human's priority");
        };
        let shortcut = self.shortcuts.kept[index];
        self.keep_undo_point(false);
        self.replay.log.push(Entry::Shortcut(ShortcutEntry::new(
            d.decider.get(),
            shortcut,
            count,
        )));
        let turn = self.board.turn().number();
        let decisions = on_board!(&self.board, b => b.state.budgets().decisions);
        self.shortcuts.running = Some(Running {
            shortcut: index,
            count,
            progress: Progress::default(),
            entry: self.replay.log.len() - 1,
            began: (turn, decisions),
        });
        self.shortcuts.offers = None;
        self.passing = [None; Seat::MAX];
        journal::info(
            "session",
            "shortcut started",
            json!({ "session": self.session.0, "card": shortcut.card, "count": count }),
        );
        let c = (self.shortcut_choice(&d))
            .expect("a shortcut starts where its first step can be taken");
        self.apply_unrecorded(&d, c);
        self.at = At::Playing;
    }

    /// The answer the run under way gives decision `d`, if it gives one: the human's from the
    /// shortcut's definition, and the agent's pass after the first iteration. None where the
    /// game plays on as usual: the agent decides itself in the first iteration, and the human
    /// decides where the run ends, which this ends.
    pub(super) fn shortcut_choice(&mut self, d: &Decision<Large>) -> Option<Choice> {
        let human = self.human_decides(d.decider);
        let running = self.shortcuts.running.as_mut()?;
        if !human {
            let passes = running.progress.ran >= 1 && d.kind == DecisionKind::Priority;
            return passes
                .then(|| Choice(0))
                .filter(|&c| d.candidates.option(c) == Some(Opt::Pass));
        }
        let shortcut = self.shortcuts.kept[running.shortcut];
        let ran = running.progress.ran;
        let answer = on_board!(&self.board, b => run::answer(
            &self.table,
            &b.state,
            &d.relayout(),
            shortcut,
            &[],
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

    /// Stops the agent's run where the agent just took decision `d` with `c`, in the first
    /// iteration, if that did anything but pass.
    pub(super) fn shortcut_answered_by_agent(&mut self, d: &Decision<Large>, c: Choice) {
        let acted = d.kind == DecisionKind::Priority && d.candidates.option(c) != Some(Opt::Pass);
        if acted
            && self
                .shortcuts
                .running
                .as_ref()
                .is_some_and(|r| r.progress.ran == 0)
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
        self.shortcuts.told = Some((shortcut.card, ran));
        journal::info(
            "session",
            "shortcut ended",
            json!({ "session": self.session.0, "card": shortcut.card, "ran": ran }),
        );
    }

    /// Adds to `view` the game log's line for the run that ended since the view before, if
    /// one did: before the line of a player losing or winning, which the run brought about.
    pub(super) fn tell_loop(&self, view: &mut crate::protocol::PlayerView) {
        use crate::protocol::{GameEvent, Side};
        let Some((card, count)) = self.shortcuts.shown else {
            return;
        };
        let told = GameEvent::Loop {
            player: Side::YOU,
            card: card.to_owned(),
            count: u64::from(count),
        };
        let ends = |e: &GameEvent| matches!(e, GameEvent::Lose { .. } | GameEvent::Win { .. });
        let at = view
            .events
            .iter()
            .position(ends)
            .unwrap_or(view.events.len());
        view.events.insert(at, told);
    }

    /// Starts again, in a replay, the run its record has at the human's priority `d`.
    pub(super) fn replay_shortcut(&mut self, entry: &ShortcutEntry) -> Result<(), SessionError> {
        let started_here =
            matches!(&self.at, At::Human(_, open) if self.open_seat(open).get() == entry.seat);
        if !started_here {
            return Err(self.parted("a shortcut from a seat that does not decide"));
        }
        let index = (self.shortcuts.kept.iter().position(|c| entry.is_of(c)))
            .filter(|&i| self.shortcut_begins(i))
            .ok_or_else(|| self.parted("a shortcut the game can't start"))?;
        self.start_shortcut(index, entry.count);
        Ok(())
    }

    /// Applies `c` to `d` as the run under way answers it, which the choice log does not
    /// record: replaying the run's entry answers it again.
    pub(super) fn apply_unrecorded(&mut self, d: &Decision<Large>, c: Choice) {
        self.board.apply(&self.table, c, &mut self.chance);
        self.after_apply(d);
    }
}
