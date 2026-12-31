//! [`Asking`]: the answers a run that may pause is given, carried in the sink so a question
//! can be asked from any depth of the rules (architecture §7.3).
//!
//! A resolution's body asks its questions through the resolution it runs in. A replacement
//! effect's choice (see [CR 616.1]) can come up below code that has no resolution to ask
//! through: the draw of the draw step, or a draw in the middle of a body that never declared
//! it asks. The record of answers, and the question a run stopped at, live here instead,
//! beside the events, which go everywhere the rules do.
//!
//! A run that may pause is run on a copy of the state with the record so far. A question
//! the record cannot answer is kept here and the run stops: the code that asked returns
//! [`Full`](crate::fixed::Full::here()), which every function of the rules already passes up, and
//! whoever opened the run tells the two apart with [`Asking::paused`]. The copy is then
//! discarded and the question waits in the committed state's `pending` with the record.
//!
//! A run also replays the random outcomes its earlier runs produced before their questions:
//! a card picked at random or a coin flip ([`crate::chance`]) is recorded in the record, in
//! the order it came among the answers, and a later run reads it back instead of the game's
//! randomness. A state determinized for search draws from other random streams, so a run
//! there would otherwise pick another card than the run that asked the question did, and
//! the recorded answers would answer another card's questions.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
//!
//! Implements: none. Records answers and the question that paused a run.

use crate::decision::{Choice, Decision};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small};
use crate::pending::{secret_answer, secret_entry};

/// The answers of the run under way, how many it has used, and the question it stopped at.
#[derive(Debug, Default)]
pub struct Asking<L: Layout = Small> {
    record: L::Queue<L::Index, 32>,
    used: usize,
    /// The record's entries, by position, that hold a random outcome rather than an answer
    /// (bit `i` for entry `i`; [`crate::state::Resolving`], "Random outcomes").
    random: u32,
    /// Which random outcomes encode slots. Like the stopped question's
    /// hidden flag, this survives `end()` until the next run begins.
    random_slots: u32,
    /// Which answers were chosen in secret. It too survives `end()` until the next run begins.
    secrets: u32,
    /// The record and random entries of the run that ended last, for [`Asking::take_record`].
    ended: (L::Queue<L::Index, 32>, u32),
    /// Whether a question the record cannot answer stops the run: the run is on a copy of the
    /// state, which the caller discards. Outside such a run a question takes its first
    /// candidate.
    open: bool,
    question: Option<Decision<L>>,
    /// Whether the question the run stopped at is a hidden pick, whose answer is recorded as
    /// the slot picked ([`crate::state::Resolving`], "Hidden picks"). It outlives
    /// [`Asking::end`], for the caller to read with [`Asking::take_hidden`].
    hidden: bool,
    /// Whether an entry copy replacement paused the run. Scenario traces read this
    /// after [`Asking::end`] to tell this choice apart from other optional picks.
    /// [`Asking::begin`] clears it, so a mark left by an earlier run that nothing took
    /// cannot label a later question, such as the copy's own enters trigger, as a copy
    /// choice.
    enter_as_copy: bool,
}

impl<L: Layout> Asking<L> {
    /// Starts a run that answers from `record`, then stops at the first question it cannot
    /// answer if `open`.
    #[inline]
    pub fn begin(&mut self, record: &[L::Index], open: bool) -> Result<(), Full> {
        self.begin_replaying(record, 0, open)
    }

    /// [`Asking::begin`] with the entries of `record` that `random` marks (bit `i` for entry
    /// `i`) read as the random outcomes of earlier runs ([`Asking::random_outcome`]).
    #[inline]
    pub fn begin_replaying(
        &mut self,
        record: &[L::Index],
        random: u32,
        open: bool,
    ) -> Result<(), Full> {
        self.record.clear();
        for &answer in record {
            self.record.push(answer)?;
        }
        self.random = random;
        self.random_slots = 0;
        self.secrets = 0;
        self.ended.0.clear();
        self.ended.1 = 0;
        self.used = 0;
        self.open = open;
        self.question = None;
        self.hidden = false;
        self.enter_as_copy = false;
        Ok(())
    }

    /// Ends the run. Returns the question it stopped at, if it did. The record, with the
    /// random outcomes the run added to it, is kept for [`Asking::take_record`] until the
    /// next run begins.
    #[inline]
    pub fn end(&mut self) -> Option<Decision<L>> {
        core::mem::swap(&mut self.ended.0, &mut self.record);
        self.ended.1 = core::mem::take(&mut self.random);
        self.record.clear();
        self.used = 0;
        self.open = false;
        self.question.take()
    }

    /// The record the last run ended with, and the entries of it that hold random outcomes:
    /// the record it began with, and each random outcome it produced past that record before
    /// its question. A paused resolution keeps both for its next run.
    #[inline]
    pub fn take_record(&mut self) -> (L::Queue<L::Index, 32>, u32) {
        core::mem::take(&mut self.ended)
    }

    /// The outcome an earlier run of the body recorded for the random event the run has come
    /// to, if the record's next entry holds one.
    #[inline]
    pub fn random_outcome(&mut self) -> Option<L::Index> {
        let marked = u32::try_from(self.used)
            .ok()
            .and_then(|i| self.random.checked_shr(i))
            .is_some_and(|bits| bits & 1 != 0);
        if !marked {
            return None;
        }
        let &outcome = self.record.as_slice().get(self.used)?;
        self.used += 1;
        Some(outcome)
    }

    /// A random card pick records a slot. Mark both fresh picks and picks
    /// read back during a retry, so the next pause knows how to widen them.
    pub(crate) fn random_pick(&mut self) -> Option<&mut L::Index> {
        let position = self.used;
        let answer = self.random_outcome();
        if self.open && (answer.is_some() || position == self.record.len()) {
            // note_random rejects a new outcome past the mask's capacity.
            if position < u32::BITS as usize {
                self.random_slots |= 1 << position;
            }
        }
        answer?;
        self.record.as_mut_slice().get_mut(position)
    }

    /// The next entry, for a pick whose card the run then shows to every player, as a discard
    /// does: `(entry, true)` for the slot an earlier run recorded the pick took
    /// ([`Asking::note_pick`], [`Asking::settle_pick`]), `(entry, false)` for an answer still
    /// given as an index into the question's candidates.
    ///
    /// Such a pick is recorded as a slot because which cards in a hand are interchangeable, and
    /// so how many answers its question has, depends on cards the other players don't know. A
    /// state determinized for one of them can give the question other candidates, where an
    /// index would name another card or none, and can ask it where the first run took the only
    /// candidate without asking, or the other way round, so that every later answer would be
    /// read for the wrong question.
    pub fn recorded_pick(&mut self) -> Option<(L::Index, bool)> {
        let position = self.used;
        let &entry = self.record.as_slice().get(position)?;
        self.used += 1;
        let slot = u32::try_from(position)
            .ok()
            .and_then(|i| self.random.checked_shr(i))
            .is_some_and(|bits| bits & 1 != 0);
        if slot {
            self.mark_slot(position);
        }
        Some((entry, slot))
    }

    /// Replaces the entry [`Asking::recorded_pick`] just read with `slot`, the
    /// [`crate::state::hidden_pick_answer`] of the card the pick took, which every later run reads
    /// back. The record marks it as an outcome, not an answer to a question, and as a slot that
    /// follows its card when the layout widens.
    pub fn settle_pick(&mut self, slot: L::Index) -> Result<(), Full> {
        let position = self.used.checked_sub(1).ok_or(Full::here())?;
        let bit = u32::try_from(position)
            .ok()
            .and_then(|i| 1u32.checked_shl(i))
            .ok_or(Full::here())?;
        *self
            .record
            .as_mut_slice()
            .get_mut(position)
            .ok_or(Full::here())? = slot;
        self.random |= bit;
        self.mark_slot(position);
        Ok(())
    }

    /// Records `slot`, the [`crate::state::hidden_pick_answer`] of the card a pick took without
    /// asking, past the record's end as [`Asking::note_random`] records an outcome, so that a
    /// later run reads it back whether or not its own question would be asked.
    pub fn note_pick(&mut self, slot: L::Index) -> Result<(), Full> {
        if !self.open || self.used != self.record.len() {
            return Ok(());
        }
        let position = self.used;
        self.note_random(slot)?;
        self.mark_slot(position);
        Ok(())
    }

    /// Marks the entry at `position` as a slot for the next pause.
    fn mark_slot(&mut self, position: usize) {
        if position < u32::BITS as usize {
            self.random_slots |= 1 << position;
        }
    }

    /// The random pick entries of the run that just ended.
    pub fn random_slots(&self) -> u32 {
        self.random_slots
    }

    /// Records `outcome`, the result of a random event the record holds none for, so that a
    /// later run of a body that pauses replays it. Only an open run that has used its whole
    /// record adds to it: a run that cannot pause is never run again, and a random event met
    /// before the record's end is one the earlier runs did not meet. A record too long for
    /// `random` to mark is refused as a full record is.
    #[inline]
    pub fn note_random(&mut self, outcome: L::Index) -> Result<(), Full> {
        if !self.open || self.used != self.record.len() {
            return Ok(());
        }
        let position = u32::try_from(self.used).map_err(|_| Full::here())?;
        self.random |= 1u32.checked_shl(position).ok_or(Full::here())?;
        self.record.push(outcome)?;
        self.used += 1;
        Ok(())
    }

    /// Reads the recorded answer to `d`, a question that `by` answers in secret, and marks its
    /// entry so that a state dealt for another player can draw it again. `None` where the record
    /// holds no answer yet, or `d` has a single answer that is taken without asking unless
    /// `forced`.
    pub fn recorded_secret(&mut self, d: &Decision<L>, forced: bool, by: Seat) -> Option<Choice> {
        if d.len() == 1 && !forced {
            return None;
        }
        let position = self.used;
        let entry = self.record.as_mut_slice().get_mut(position)?;
        let (answer, _) = secret_answer::<L>(*entry);
        *entry = secret_entry::<L>(answer, by);
        self.secrets |= u32::try_from(position)
            .ok()
            .and_then(|i| 1u32.checked_shl(i))
            .unwrap_or(0);
        self.used += 1;
        Some(Choice(answer.into()))
    }

    /// The record's entries the run read that were chosen in secret, for
    /// [`crate::state::State::keep_secret_answers`].
    #[inline]
    pub fn secret_answers(&self) -> u32 {
        self.secrets
    }

    /// Reads a single index, such as a candidate position or a hidden pick's slot.
    #[inline]
    pub fn recorded_index(&mut self) -> Option<L::Index> {
        let &answer = self.record.as_slice().get(self.used)?;
        self.used += 1;
        Some(answer)
    }

    // A game can widen between writing and reading an answer. Only the original
    // maximum determines whether the amount takes one entry or four 16-bit words.
    fn number_words(max: L::Count) -> usize {
        if max <= L::Count::from(u8::MAX) { 1 } else { 4 }
    }

    /// Records the amount selected from a range, including a pick of either endpoint.
    pub fn record_number(
        max: L::Count,
        choice: Choice,
        mut push: impl FnMut(L::Index) -> Result<(), Full>,
    ) -> Result<(), Full> {
        let mut number: u64 = choice.in_range(max).ok_or_else(Full::here)?.into();
        for _ in 0..Self::number_words(max) {
            let word = usize::try_from(number & u64::from(u16::MAX)).map_err(|_| Full::here())?;
            push(L::Index::try_from(word).map_err(|_| Full::here())?)?;
            number >>= 16;
        }
        Ok(())
    }

    /// Reads an amount recorded by [`Self::record_number`]. An incomplete answer
    /// leaves the next entry untouched.
    pub fn recorded_number(&mut self, max: L::Count) -> Option<u64> {
        let end = self.used + Self::number_words(max);
        let words = self.record.as_slice().get(self.used..end)?;
        self.used = end;
        Some(words.iter().rev().fold(0, |high, &word| {
            (high << 16) | u64::from(Into::<u16>::into(word))
        }))
    }

    /// Whether a question with no recorded answer stops the run.
    #[inline]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// How many more entries the record can hold of which a random outcome may be one: `random` marks
    /// no later entry. A choice that leads to another random outcome is offered only where both fit.
    pub fn room(&self) -> usize {
        (u32::BITS as usize).saturating_sub(self.used)
    }

    /// Stops the run at `question`. The caller returns [`Full`] to unwind.
    #[inline]
    #[track_caller]
    pub fn stop(&mut self, question: Decision<L>) -> Full {
        debug_assert!(self.open, "a run stopped that cannot pause");
        self.question = Some(question);
        Full::here()
    }

    /// Notes that the question the run is stopping at is a hidden pick.
    #[inline]
    pub fn stop_hidden(&mut self) {
        self.hidden = true;
    }

    /// Whether the question the last run stopped at is a hidden pick, forgetting it.
    #[inline]
    pub fn take_hidden(&mut self) -> bool {
        core::mem::take(&mut self.hidden)
    }

    /// Marks the stop at a copy choice made as a permanent enters the battlefield.
    pub fn mark_enter_as_copy(&mut self) {
        debug_assert!(self.paused());
        self.enter_as_copy = true;
    }

    /// Takes the marker for the stop just reached. The trace takes it at each decision.
    pub fn take_enter_as_copy(&mut self) -> bool {
        core::mem::take(&mut self.enter_as_copy)
    }

    /// Whether the run stopped at a question, so that the [`Full`] it returned is that stop
    /// and not a capacity running out.
    #[inline]
    pub fn paused(&self) -> bool {
        self.question.is_some()
    }
}
