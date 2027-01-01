//! A paused resolution's record of answers and random outcomes (architecture §7.3).
//!
//! Implements: none. Stores the answers a paused resolution was given and what chance produced in it.

use crate::bitboard::Bitboard;
use crate::decision::Decision;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue, Small};
use crate::pending::Pending;
use crate::player_set::PlayerSet;
use crate::state::State;

/// A paused resolution (architecture §7.3), or a step's paused turn-based actions
/// ([`Pending::StepActions`]): the answers it has been given so far, and the question it
/// stopped at. The committed state is still the state before the resolution or the actions
/// began, except that it keeps known what the runs showed.
///
/// # Hidden picks
///
/// A pick a player makes without revealing it ([`vellum_card::Effect::Choose`] with `hidden`;
/// see [CR 101.4a]) is recorded as the slot picked ([`hidden_pick_answer`]), not as an index into
/// its candidates: which of a hand's cards a filter accepts is hidden from the other players,
/// so a state determinized for one of them may give the question other candidates, and an
/// index would name another card. The slot matters because "each player must clearly
/// indicate which face-down card they are choosing." The `hidden` mask identifies slot
/// entries. Determinization deals each player-selected slot a card the pick's filter accepts
/// ([`crate::observation::Observation::determinize`]).
///
/// # Random outcomes
///
/// The record also includes each random outcome that came before a question.
/// The `random` mask marks all of them. The `hidden` mask marks a random card pick
/// as a slot ([`hidden_pick_answer`]) so it follows the card when the layout changes.
/// Coin flips and die rolls keep their numeric values. Each later run reads back
/// those outcomes ([`crate::asking`]) so it meets the same cards and asks the same
/// questions. A state determinized for search draws
/// from random streams dealt anew ([`crate::observation::Observation::determinize`]), and would
/// otherwise pick another card than the one the recorded answers are about.
///
/// [CR 101.4a]: https://yawgatog.com/resources/magic-rules/#R1014a
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolving<L: Layout = Small> {
    pub record: L::Queue<L::Index, 32>,
    pub question: Decision<L>,
    /// What each player knew as the resolution began. Every run of the body starts from it,
    /// not from what earlier runs showed, so a run asks its questions with the candidates the
    /// first run asked them with and each recorded index names the answer it named then.
    /// The kernel's own: [`State::pause_resolution`] keeps it and
    /// [`State::resume_resolution`] gives it back, so nothing else decides what a player
    /// knows.
    pub(crate) knowledge: L::PerPlayer<Bitboard<L::Slot>>,
    /// The record's slot entries, one bit per position. An entry also marked
    /// in `random` was picked at random. Only the others are player choices
    /// whose filters constrain determinization.
    pub(crate) hidden: u32,
    /// The record's entries, by position, that hold a random outcome rather than an answer
    /// (bit `i` for entry `i`; "Random outcomes").
    pub random: u32,
    /// Whether the question is a hidden pick, whose answer [`State::record_answer`] marks as
    /// one.
    pub(crate) asks_hidden: bool,
    /// The seats that confirmed lone mana plans when this resolution began. Replaying the
    /// body to a question must consume the same answers after a player changes stops.
    pub asks_payment: PlayerSet,
    /// The record's entries, by position, that only the player who gave them may know
    /// (bit `i` for entry `i`). Each holds its chooser beside its answer.
    pub(crate) secrets: u32,
}

/// Where a secret entry of a record keeps its chooser: one more than the seat, above the answer's
/// own four bits. A paused run has no room for a list of choosers beside its record.
const CHOOSER: u8 = 4;

/// The record's entry for `answer`, chosen in secret by `by`.
pub(crate) fn secret_entry<L: Layout>(answer: L::Index, by: Seat) -> L::Index {
    let tagged = (usize::from(by.get() + 1) << CHOOSER) | (Into::<usize>::into(answer) & 0xf);
    L::Index::try_from(tagged)
        .ok()
        .expect("a seat and an answer fit an index")
}

/// The answer a secret entry of a record holds, and who gave it.
pub(crate) fn secret_answer<L: Layout>(entry: L::Index) -> (L::Index, Option<Seat>) {
    let entry: usize = entry.into();
    let chooser = u8::try_from(entry >> CHOOSER)
        .ok()
        .and_then(|n| n.checked_sub(1));
    let answer = L::Index::try_from(entry & 0xf).ok().expect("four bits");
    (answer, chooser.map(Seat::new))
}

impl<L: Layout> State<L> {
    /// Keeps with the paused run which entries of its record were chosen in secret
    /// ([`crate::asking::Asking::secret_answers`]).
    #[inline]
    pub fn keep_secret_answers(&mut self, secrets: u32) {
        if let Some(paused) = self.pending.paused_mut() {
            paused.secrets = secrets;
        }
    }
}

impl<L: Layout> Pending<L> {
    /// [`Pending::paused`], to change it.
    pub(crate) fn paused_mut(&mut self) -> Option<&mut Resolving<L>> {
        if let Pending::Resolving(r)
        | Pending::StepActions(r)
        | Pending::TurnStart(r)
        | Pending::ReplacingLoss(r)
        | Pending::Returning(r)
        | Pending::PlayingLand { paused: r, .. } = self
        {
            Some(r)
        } else {
            None
        }
    }
}

impl Copy for Resolving<Small> {}

/// Every field, but the hidden picks and random outcomes only where there are any: a
/// resolution with none hashes as it did before they were recorded, so the states the
/// benchmark corpora pin by their hashes still hash the same.
impl<L: Layout> std::hash::Hash for Resolving<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let Resolving {
            record,
            question,
            knowledge,
            hidden,
            random,
            asks_hidden,
            asks_payment,
            secrets,
        } = self;
        (record, question, knowledge).hash(h);
        if *hidden != 0 || *asks_hidden {
            (hidden, asks_hidden).hash(h);
        }
        if *random != 0 {
            random.hash(h);
        }
        if *secrets != 0 {
            secrets.hash(h);
        }
        // A resolution no seat confirms payments in hashes as it did before the field.
        match asks_payment.sole() {
            Some(seat) => seat.hash(h),
            None if !asks_payment.is_empty() => asks_payment.hash(h),
            None => {}
        }
    }
}

impl<L: Layout> Resolving<L> {
    /// Whether the question is a hidden pick, answered with the slot picked.
    #[inline]
    pub fn asks_hidden(&self) -> bool {
        self.asks_hidden
    }

    /// The slots the hidden picks recorded so far picked, in the order picked; a pick of
    /// nothing names none.
    pub fn hidden_picks(&self) -> impl Iterator<Item = L::Slot> + '_ {
        let mut choices = self.hidden & !self.random;
        self.record.iter().filter_map(move |&answer| {
            let chosen = choices & 1 != 0;
            choices >>= 1;
            chosen.then(|| hidden_pick_of::<L>(answer)).flatten()
        })
    }

    /// The recorded answers to questions, in the order given, without the random outcomes
    /// recorded among them.
    pub fn answers(&self) -> impl Iterator<Item = L::Index> + '_ {
        let random = self.random;
        self.record
            .iter()
            .enumerate()
            .filter_map(move |(i, &answer)| {
                let marked = u32::try_from(i)
                    .ok()
                    .and_then(|i| random.checked_shr(i))
                    .is_some_and(|bits| bits & 1 != 0);
                (!marked).then_some(answer)
            })
    }

    /// The answer that the record's entry `word` at `position` holds: the entry itself, less the
    /// chooser that a secret one keeps with it.
    pub fn answer_in(&self, position: usize, word: L::Index) -> L::Index {
        let marked = u32::try_from(position)
            .ok()
            .and_then(|i| self.secrets.checked_shr(i))
            .is_some_and(|bits| bits & 1 != 0);
        if marked {
            secret_answer::<L>(word).0
        } else {
            word
        }
    }

    /// Each recorded value and whether it encodes a slot that changes with the layout.
    pub(crate) fn recorded_answers(&self) -> impl Iterator<Item = (L::Index, bool)> + '_ {
        let mut hidden = self.hidden;
        self.record.iter().map(move |&answer| {
            let is_hidden = hidden & 1 != 0;
            hidden >>= 1;
            (answer, is_hidden)
        })
    }
}

/// The record's entry for a hidden pick of `slot`, or of nothing ([`Resolving`], "Hidden
/// picks"): 0 for nothing, else one more than the slot's index.
#[inline]
pub fn hidden_pick_answer<L: Layout>(slot: Option<L::Slot>) -> L::Index {
    let n = slot.map_or(0, |slot| slot.index() + 1);
    L::Index::try_from(n)
        .ok()
        .expect("a slot's index and one more fit an index")
}

/// The slot a hidden pick's record entry names ([`hidden_pick_answer`]).
#[inline]
pub fn hidden_pick_of<L: Layout>(answer: L::Index) -> Option<L::Slot> {
    let n: usize = answer.into();
    n.checked_sub(1).map(L::Slot::from_index)
}
