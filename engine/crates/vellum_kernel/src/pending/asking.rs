//! The mutators that open and settle the open question ([`super::Pending`]), and that keep a paused
//! resolution's answers while it waits.
//!
//! Implements: none. Stores and clears the question the rules are waiting on.

use crate::bitboard::Bitboard;
use crate::decision::Decision;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::State;

use super::{PausedRun, Pending, Resolving};

impl<L: Layout> State<L> {
    /// Opens the question of a machine step, or replaces the one open with its next: a
    /// casting that reached its next step is asked again whole. A resolution pauses through
    /// [`State::pause_resolution`], which keeps what it must remember.
    #[inline]
    pub fn ask(&mut self, question: Pending<L>) {
        debug_assert!(
            !matches!(
                question,
                Pending::None
                    | Pending::Resolving(_)
                    | Pending::StepActions(_)
                    | Pending::TurnStart(_)
                    | Pending::ReplacingLoss(_)
                    | Pending::Returning(_)
                    | Pending::PlayingLand { .. }
            ),
            "a question to open"
        );
        self.pending = question;
    }

    /// Settles the open question: priority, or nothing, is what is asked next.
    #[inline]
    pub fn settle_question(&mut self) {
        self.pending = Pending::None;
    }

    /// Pauses the resolution of the stack's top at `question`, with the answers its body has
    /// been given so far (architecture §7.3). What each player knew as the resolution began
    /// is kept from its first pause: every run of the body starts from that.
    ///
    /// `asks_hidden` says the question is a hidden pick ([`Resolving`], "Hidden picks"). The
    /// record's hidden picks are kept from the pause before, together with the one its
    /// answer added. `random` marks the record's random outcomes ([`Resolving`], "Random
    /// outcomes"): those of the earlier runs, and those this run added past them.
    /// `random_slots` marks the subset that must follow a card when slots move.
    #[inline]
    pub fn pause_resolution(
        &mut self,
        record: L::Queue<L::Index, 32>,
        random: u32,
        random_slots: u32,
        question: Decision<L>,
        asks_hidden: bool,
    ) {
        debug_assert_eq!(
            random_slots & !random,
            0,
            "a random pick is a random outcome"
        );
        let (knowledge, hidden, asks_payment) = if let Pending::Resolving(r) = &self.pending {
            (r.knowledge.clone(), r.hidden, r.asks_payment)
        } else {
            (self.knowledge.clone(), 0, self.profile().asks_payment)
        };
        self.pending = Pending::Resolving(Resolving {
            record,
            question,
            knowledge,
            hidden: hidden | random_slots,
            random,
            asks_hidden,
            asks_payment,
            secrets: 0,
        });
    }

    /// Pauses `run`, a run outside a resolution, at `question`, a replacement effect's
    /// choice, with the answers given so far. What each player
    /// knew as the run began is kept from its first pause, as
    /// [`State::pause_resolution`] keeps it. `random` and `random_slots` mark the random outcomes
    /// among the record as they do there, so that the next run rolls the same dice.
    #[inline]
    pub fn pause_run(
        &mut self,
        record: L::Queue<L::Index, 32>,
        (random, random_slots): (u32, u32),
        question: Decision<L>,
        run: PausedRun<L::Slot>,
    ) {
        let (knowledge, hidden) = match self.pending.paused() {
            Some(r) => (r.knowledge.clone(), r.hidden),
            None => (self.knowledge.clone(), 0),
        };
        let paused = Resolving {
            record,
            question,
            knowledge,
            hidden: hidden | random_slots,
            random,
            asks_hidden: false,
            asks_payment: crate::player_set::PlayerSet::NOBODY,
            secrets: 0,
        };
        self.pending = match run {
            PausedRun::StepActions => Pending::StepActions(paused),
            PausedRun::TurnStart => Pending::TurnStart(paused),
            PausedRun::Returning => Pending::Returning(paused),
            PausedRun::ReplacingLoss => Pending::ReplacingLoss(paused),
            PausedRun::PlayingLand {
                slot,
                face,
                pay_life,
            } => Pending::PlayingLand {
                paused,
                slot,
                face,
                pay_life,
            },
        };
    }

    /// Settles the open question so that a resolution's body, or a step's turn-based
    /// actions, run from their start. If it was paused, each player knows again what they knew
    /// as it began, which [`State::pause_resolution`] kept: a run asks its questions with the
    /// candidates the first run asked them with (architecture §7.3). Returns the cards some player knew
    /// beyond that, which the earlier runs revealed and chance must not count as revealed
    /// again ([`crate::chance`]); none for a resolution that was not paused.
    #[inline]
    pub fn resume_resolution(&mut self) -> Bitboard<L::Slot> {
        let revealed = match self.pending.paused() {
            Some(r) => {
                let knowledge = r.knowledge.clone();
                self.restore_knowledge(knowledge)
            }
            None => Bitboard::EMPTY,
        };
        self.pending = Pending::None;
        revealed
    }

    /// Has a paused run ([`Pending::paused`]) start over, with none of the answers and random
    /// outcomes it recorded, from what each player knows now: a player left the game (see
    /// CR 800.4a), so its questions may have other candidates, and an index recorded for one of
    /// them could name another answer. Nothing if no run is paused.
    #[cold]
    pub fn forget_answers(&mut self) {
        let knowledge = self.knowledge.clone();
        if let Pending::Resolving(r)
        | Pending::StepActions(r)
        | Pending::TurnStart(r)
        | Pending::ReplacingLoss(r)
        | Pending::Returning(r)
        | Pending::PlayingLand { paused: r, .. } = &mut self.pending
        {
            r.record = Default::default();
            r.hidden = 0;
            r.random = 0;
            r.asks_hidden = false;
            r.knowledge = knowledge;
        }
    }

    /// Records the answer to a paused resolution's or step's question, for it to run again
    /// with: for a hidden pick, the [`hidden_pick_answer`] of the slot picked, which the
    /// record then marks as one.
    ///
    /// # Panics
    ///
    /// If neither is paused.
    #[inline]
    pub fn record_answer(&mut self, answer: L::Index) -> Result<(), Full> {
        let (Pending::Resolving(r)
        | Pending::StepActions(r)
        | Pending::TurnStart(r)
        | Pending::ReplacingLoss(r)
        | Pending::Returning(r)
        | Pending::PlayingLand { paused: r, .. }) = &mut self.pending
        else {
            unreachable!("a paused resolution or step");
        };
        if r.asks_hidden {
            // `hidden` marks the first 32 entries, one bit each, as many as a `Small`
            // record holds. A `Large` record may hold more, but a hidden pick past them
            // cannot be marked, so it is refused as a full record is.
            let position = u32::try_from(r.record.len()).map_err(|_| Full::here())?;
            r.hidden |= 1u32.checked_shl(position).ok_or(Full::here())?;
        }
        r.record.push(answer)
    }
}
