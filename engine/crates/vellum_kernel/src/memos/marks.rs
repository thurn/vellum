//! A permanent's statuses, a bit each in one memo ([`Memo::Marks`]).
//! Implements: none. Stores statuses for the rules to read.

use super::{Ended, Full, Kinds, Layout, Memo, Memos, Queue, Seat, State};
use crate::bitboard::Bitboard;
use crate::object::Flag;

/// Statuses of a permanent, a bit each. A status ends with its object, as every memo does
/// (see CR 400.7), or earlier where the rule that reads it clears it. Two bytes rather than a
/// `u16`, whose alignment would make every entry of the memo store larger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ObjectMarks([u8; 2]);

impl ObjectMarks {
    const fn of(bits: u16) -> ObjectMarks {
        ObjectMarks(bits.to_le_bytes())
    }

    /// No status.
    pub const NONE: ObjectMarks = ObjectMarks::of(0);
    /// The permanent doesn't untap during its controller's next untap step, which clears the
    /// mark whether it was tapped or not. Written only in a game with
    /// [`crate::Capability::SkipsUntap`].
    pub const SKIPS_NEXT_UNTAP: ObjectMarks = ObjectMarks::of(1 << 0);
    /// The creature is renowned (see CR 702.112b), until it leaves the battlefield. The layers
    /// read it. No rule writes it yet.
    pub const RENOWNED: ObjectMarks = ObjectMarks::of(1 << 1);
    /// The Mount is saddled (see CR 702.171b) until end of turn, when "until end of turn"
    /// effects end. The layers read it. No rule writes it yet.
    pub const SADDLED: ObjectMarks = ObjectMarks::of(1 << 2);
    /// The permanent with echo owes its echo cost: set as it enters the battlefield or
    /// changes control, only in a game with [`crate::Capability::Echo`], and cleared when its
    /// controller's upkeep ends.
    pub const ECHO_DUE: ObjectMarks = ObjectMarks::of(1 << 3);
    /// The creature was exerted (see CR 701.43a): it doesn't untap during the next untap step
    /// of the player who exerted it, whose seat [`ObjectMarks::exerted_by`] keeps in the bits
    /// above this one, and that untap step clears the mark whoever controls the creature then.
    /// Each other player whose exertion waits too has a [`Memo::AlsoExertedBy`]: write and read
    /// them together with [`State::exert`], [`State::exerters`] and [`State::end_exertions`].
    /// Written only in a game with [`crate::Capability::AttackChoices`].
    pub const EXERTED: ObjectMarks = ObjectMarks::of(1 << 4);
    /// The bits of [`ObjectMarks::EXERTED`]'s seat: three, for up to [`Seat::MAX`] players.
    const EXERTER_SHIFT: u8 = 5;
    /// [`ObjectMarks::EXERTED`] with the seat of the player who exerted the creature.
    pub const EXERT: ObjectMarks = ObjectMarks::of(0b1111 << 4);

    /// The permanent is suspected (see CR 701.60b), until it leaves the battlefield or an effect
    /// ends it. What it has while it is suspected is a layer effect that starts with the mark
    /// ([`vellum_card::SUSPECTED_KEYWORDS`]) and ends with it ([`State::end_suspected`]). The
    /// layers read the mark only for an effect on "suspected creatures"
    /// ([`vellum_card::Filter::Suspected`]).
    pub const SUSPECTED: ObjectMarks = ObjectMarks::of(1 << 8);
    /// The permanent is harnessed (see CR 701.64b), until it leaves the battlefield. The layers
    /// read it: its ∞ abilities are withheld until then.
    pub const HARNESSED: ObjectMarks = ObjectMarks::of(1 << 9);
    /// The permanent has dealt damage since it became the object it is
    /// ([`vellum_card::Filter::HasDealtDamage`]), until it leaves the battlefield. The layers
    /// read it. Written only in a game with [`crate::Capability::DealtDamageMark`].
    pub const DEALT_DAMAGE: ObjectMarks = ObjectMarks::of(1 << 12);

    /// Counters of any kind were put on the permanent this turn, or it was given some as it
    /// entered (see CR 122.6). Written only in a game with
    /// [`crate::Capability::FirstCounters`], and cleared as the next turn begins.
    pub const COUNTERS_PUT: ObjectMarks = ObjectMarks::of(1 << 10);

    /// +1/+1 counters were put on the permanent this turn, or it was given some as it entered.
    /// Written and cleared with [`ObjectMarks::COUNTERS_PUT`], for a card that asks of them alone
    /// ([`vellum_card::Condition::FirstCountersOfKindThisTurn`]).
    pub const PLUS_ONE_PUT: ObjectMarks = ObjectMarks::of(1 << 14);

    /// The card has suspend by an effect (see CR 702.62a), while it stays in the exile zone it
    /// was given it in: it has the abilities of [`vellum_card::designations::SUSPEND`] there, and
    /// the only other statuses of a card in exile are [`ObjectMarks::RETURNS_TO_HAND`],
    /// [`ObjectMarks::RETURNS_TO_GRAVEYARD`], [`ObjectMarks::RETURNING`] and
    /// [`ObjectMarks::EXILED_LEAVING_STACK`]. Written only in a game with
    /// [`crate::Capability::GivesSuspend`].
    pub const SUSPEND: ObjectMarks = ObjectMarks::of(1 << 11);

    /// The card in exile was exiled from its owner's hand until a permanent leaves the battlefield
    /// ([`Memo::ExiledUntil`]), so it returns there and not to the battlefield (see CR 610.3).
    /// Only that return reads it, and it ends as the card leaves exile.
    pub const RETURNS_TO_HAND: ObjectMarks = ObjectMarks::of(1 << 13);

    /// The card in exile was exiled from its owner's graveyard until a permanent leaves the
    /// battlefield ([`Memo::ExiledUntil`]), so it returns there (see CR 610.3), as
    /// [`ObjectMarks::RETURNS_TO_HAND`] says of a card from a hand. It is one of the bits of the seat
    /// in [`ObjectMarks::EXERT`], which only an exerted creature has.
    pub const RETURNS_TO_GRAVEYARD: ObjectMarks = ObjectMarks::of(1 << ObjectMarks::EXERTER_SHIFT);

    /// The permanent this card in exile was exiled until the leaving of has left, and the card
    /// returns as soon as the engine can ask what it, or a card returning with it, chooses as it
    /// enters ([`crate::pending::Pending::Returning`]). No player gets priority before that.
    /// Written only in a game with a card that chooses as it enters. It shares the bit of
    /// [`ObjectMarks::PLUS_ONE_PUT`], which only a permanent has, so [`State::returning`] reads it
    /// of the cards in exile alone.
    pub const RETURNING: ObjectMarks = ObjectMarks::of(1 << 14);

    /// The card in exile was a spell whose flashback cost, or another cost with the same rider, was
    /// paid, and it will go back on the stack as that spell ([`State::keep_exiled_spell`]), to be
    /// exiled whenever it leaves it (see CR 702.34a). It shares its bit with
    /// [`ObjectMarks::SKIPS_NEXT_UNTAP`], which only a permanent has.
    pub const EXILED_LEAVING_STACK: ObjectMarks = ObjectMarks::of(1 << 0);

    /// The creature was declared as an attacker in the combat phase in progress
    /// ([`vellum_card::Filter::AttackedThisCombat`]), until that phase ends. Written only in a game
    /// with [`crate::Capability::AttackedThisCombat`].
    pub const ATTACKED_THIS_COMBAT: ObjectMarks = ObjectMarks::of(1 << 13);

    /// An activated ability of the permanent was activated this turn
    /// ([`vellum_card::Filter::ActivatedThisTurn`]). Written only in a game with
    /// [`crate::Capability::ReadsActivated`], and cleared as the next turn begins.
    pub const ACTIVATED_THIS_TURN: ObjectMarks = ObjectMarks::of(1 << 15);

    /// A second loyalty ability of the permanent was activated this turn, as an effect allows
    /// ([`vellum_card::PermanentRule::ActivateLoyaltyTwice`]). Written only in a game with such an
    /// effect, and cleared as the next turn begins. It shares the bit of [`ObjectMarks::SUSPEND`],
    /// which only a card in exile has.
    pub const LOYALTY_AGAIN: ObjectMarks = ObjectMarks::of(1 << 11);

    /// The card was discarded in the cleanup step in progress, whose discards are chosen one at a
    /// time and are one event (see CR 514.1), until the last of them. Written only in a game that
    /// listens for a player discarding one or more cards. No other object has both of these bits:
    /// [`ObjectMarks::ACTIVATED_THIS_TURN`] is for permanents, whose
    /// [`ObjectMarks::ATTACKED_THIS_COMBAT`] ends with the combat phase, and
    /// [`ObjectMarks::RETURNS_TO_HAND`] for cards in exile.
    pub const DISCARDED_IN_CLEANUP: ObjectMarks =
        ObjectMarks::RETURNS_TO_HAND.union(ObjectMarks::ACTIVATED_THIS_TURN);

    /// The spell on the stack was given cascade by something other than the face it is cast as
    /// or an effect on its card (see CR 702.85a), recorded as it becomes cast for
    /// [`vellum_card::Filter::HasCascade`]. It shares the bit of
    /// [`ObjectMarks::SKIPS_NEXT_UNTAP`], which only a permanent has.
    pub const SPELL_CASCADE: ObjectMarks = ObjectMarks::of(1 << 0);

    /// The statuses the layers read: renowned, saddled, suspected, harnessed and having dealt
    /// damage.
    pub const LAYER_INPUTS: ObjectMarks = ObjectMarks::RENOWNED
        .union(ObjectMarks::SADDLED)
        .union(ObjectMarks::SUSPECTED)
        .union(ObjectMarks::HARNESSED)
        .union(ObjectMarks::DEALT_DAMAGE);

    /// Exerted by `player` ([`ObjectMarks::EXERTED`]).
    #[must_use]
    pub const fn exerted_by(player: Seat) -> ObjectMarks {
        ObjectMarks::of(
            ObjectMarks::EXERTED.bits() | ((player.get() as u16) << ObjectMarks::EXERTER_SHIFT),
        )
    }

    /// The player who exerted the creature, if it is exerted ([`ObjectMarks::exerted_by`]), or the
    /// first of several ([`State::exerters`]).
    #[must_use]
    pub const fn exerter(self) -> Option<Seat> {
        if self.intersects(ObjectMarks::EXERTED) {
            Seat::try_new(((self.bits() >> ObjectMarks::EXERTER_SHIFT) & 0b111) as u8)
        } else {
            None
        }
    }

    /// Whether any status of `other` is here.
    #[must_use]
    pub const fn intersects(self, other: ObjectMarks) -> bool {
        self.bits() & other.bits() != 0
    }

    /// The bits, for tests and views.
    #[must_use]
    pub const fn bits(self) -> u16 {
        u16::from_le_bytes(self.0)
    }

    /// Whether every status of `other` is here.
    #[must_use]
    pub const fn contains(self, other: ObjectMarks) -> bool {
        self.bits() & other.bits() == other.bits()
    }

    /// The statuses of both.
    #[must_use]
    pub const fn union(self, other: ObjectMarks) -> ObjectMarks {
        ObjectMarks::of(self.bits() | other.bits())
    }

    /// These statuses without those of `other`.
    #[must_use]
    pub const fn minus(self, other: ObjectMarks) -> ObjectMarks {
        ObjectMarks::of(self.bits() & !other.bits())
    }

    /// Whether there is no status.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.bits() == 0
    }
}

impl<L: Layout> State<L> {
    /// The statuses of the permanent in `slot` ([`Memo::Marks`]). With no marked or
    /// designated permanent in the game, one AND.
    #[inline]
    pub fn marks(&self, slot: L::Slot) -> ObjectMarks {
        let marks = |memo| {
            if let Memo::Marks(marks) = memo {
                Some(marks)
            } else {
                None
            }
        };
        (self.memos.find(Kinds::SOLVED, slot, marks)).unwrap_or(ObjectMarks::NONE)
    }

    /// The objects with every status of `marks`. With no marked or designated permanent in
    /// the game, one AND.
    #[inline]
    pub fn marked(&self, marks: ObjectMarks) -> Bitboard<L::Slot> {
        (self.memos.of(Kinds::SOLVED).iter())
            .filter(|e| matches!(e.memo, Memo::Marks(m) if m.contains(marks)))
            .map(|e| e.slot)
            .collect()
    }

    /// Gives the permanent in `slot` the statuses of `marks` as well as those it has.
    ///
    /// # Errors
    ///
    /// If the permanent had no status and the memo store has no room.
    pub fn mark(&mut self, slot: L::Slot, marks: ObjectMarks) -> Result<(), Full> {
        debug_assert!(!marks.is_empty());
        if self.memos.kinds.0 & Kinds::SOLVED != 0
            && let Some(entry) = (self.memos.entries.as_mut_slice().iter_mut())
                .find(|e| e.slot == slot && matches!(e.memo, Memo::Marks(_)))
        {
            if let Memo::Marks(had) = entry.memo {
                entry.memo = Memo::Marks(had.union(marks));
                // `remember` marks the layers stale for a new memo the layers read. A status
                // added to the memo already here must do the same itself.
                if marks.minus(had).intersects(ObjectMarks::LAYER_INPUTS) {
                    self.flags.derived_dirty = true;
                }
            }
            Ok(())
        } else {
            self.remember(slot, Memo::Marks(marks))
        }
    }

    /// Takes the statuses of `marks` from the permanent in `slot`, ending its memo when it
    /// has none left.
    pub fn unmark(&mut self, slot: L::Slot, marks: ObjectMarks) {
        if self.memos.kinds.0 & Kinds::SOLVED == 0 {
            return;
        }
        let mut emptied = false;
        let mut taken = ObjectMarks::NONE;
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Marks(had) = e.memo
            {
                let left = had.minus(marks);
                e.memo = Memo::Marks(left);
                emptied = left.is_empty();
                taken = had.minus(left);
            }
        }
        // The memo ends empty, so ending it no longer tells the layers what it held.
        if taken.intersects(ObjectMarks::LAYER_INPUTS) {
            self.flags.derived_dirty = true;
        }
        if emptied {
            let done = (self.memos)
                .end(|e| !(e.slot == slot && matches!(e.memo, Memo::Marks(m) if m.is_empty())));
            self.settle_ended(done);
        }
    }
}

impl<L: Layout> State<L> {
    /// Forgets which permanents had counters put on them this turn
    /// ([`ObjectMarks::COUNTERS_PUT`], [`ObjectMarks::PLUS_ONE_PUT`]), as the next turn begins.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_counters_put(&mut self) {
        for slot in self.marked(ObjectMarks::COUNTERS_PUT).iter() {
            self.unmark(
                slot,
                ObjectMarks::COUNTERS_PUT.union(ObjectMarks::PLUS_ONE_PUT),
            );
        }
    }

    /// Has the permanent in `slot` stay tapped through its controller's next `steps` untap steps
    /// (see CR 502.3), one or two, whoever controls it at each. Two such effects at once use up the
    /// same steps.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn skip_untaps(&mut self, slot: L::Slot, steps: u8) -> Result<(), Full> {
        debug_assert!((1..=2).contains(&steps));
        self.mark(slot, ObjectMarks::SKIPS_NEXT_UNTAP)?;
        if steps > 1 {
            (self.object_mut(slot).flags).set(Flag::SkipsUntapAfterNext, true);
        }
        Ok(())
    }

    /// Whether the permanent in `slot` stays tapped through two untap steps of its controller yet
    /// ([`State::skip_untaps`]).
    #[inline]
    pub fn skips_untap_after_next(&self, slot: L::Slot) -> bool {
        self.object(slot).flags.has(Flag::SkipsUntapAfterNext)
    }

    /// Counts the untap step in progress as one that the permanent in `slot`, which
    /// [`ObjectMarks::SKIPS_NEXT_UNTAP`] marks, didn't untap in.
    pub fn use_up_untap_skip(&mut self, slot: L::Slot) {
        if self.skips_untap_after_next(slot) {
            (self.object_mut(slot).flags).set(Flag::SkipsUntapAfterNext, false);
        } else {
            self.unmark(slot, ObjectMarks::SKIPS_NEXT_UNTAP);
        }
    }

    /// The cards discarded in the cleanup step in progress
    /// ([`ObjectMarks::DISCARDED_IN_CLEANUP`]), which it forgets: the step has no more discards.
    #[cold]
    #[inline(never)]
    pub fn take_discarded_in_cleanup(&mut self) -> Bitboard<L::Slot> {
        let cards = self.marked(ObjectMarks::DISCARDED_IN_CLEANUP);
        for slot in cards.iter() {
            self.unmark(slot, ObjectMarks::DISCARDED_IN_CLEANUP);
        }
        cards
    }

    /// Has `cards`, in exile until a permanent left the battlefield, wait to return
    /// ([`ObjectMarks::RETURNING`]). That permanent is gone, so they are exiled until nothing any
    /// more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn wait_to_return(&mut self, cards: Bitboard<L::Slot>) -> Result<(), Full> {
        let done = (self.memos)
            .end(|e| !(cards.contains(e.slot) && matches!(e.memo, Memo::ExiledUntil(_))));
        self.settle_ended(done);
        for slot in cards.iter() {
            self.mark(slot, ObjectMarks::RETURNING)?;
        }
        Ok(())
    }

    /// The cards that wait to return ([`State::wait_to_return`]): those in exile, since the same bit
    /// says something else of a permanent. With no marked object in the game, one AND.
    #[inline]
    pub fn returning(&self) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::SOLVED == 0 {
            return Bitboard::EMPTY;
        }
        self.marked_returning()
    }

    /// [`State::returning`], once some object is marked.
    #[cold]
    #[inline(never)]
    fn marked_returning(&self) -> Bitboard<L::Slot> {
        self.marked(ObjectMarks::RETURNING) & self.in_zone(crate::state::Zone::Exile)
    }

    /// The cards that wait to return ([`State::returning`]), which wait no longer.
    #[cold]
    #[inline(never)]
    pub fn take_returning(&mut self) -> Bitboard<L::Slot> {
        let cards = self.returning();
        for slot in cards.iter() {
            self.unmark(slot, ObjectMarks::RETURNING);
        }
        cards
    }

    /// Forgets which permanents had an ability activated this turn
    /// ([`ObjectMarks::ACTIVATED_THIS_TURN`]), as the next turn begins.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_activated(&mut self) {
        for slot in self.marked(ObjectMarks::ACTIVATED_THIS_TURN).iter() {
            self.unmark(slot, ObjectMarks::ACTIVATED_THIS_TURN);
        }
    }

    /// Forgets which permanents had a second loyalty ability activated this turn
    /// ([`ObjectMarks::LOYALTY_AGAIN`]), as the next turn begins.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_loyalty_again(&mut self) {
        for slot in self.marked(ObjectMarks::LOYALTY_AGAIN).iter() {
            self.unmark(slot, ObjectMarks::LOYALTY_AGAIN);
        }
    }

    /// Has the permanent in `slot` remember that `player` activated one more of its loyalty
    /// abilities this turn than the rules allow ([`Memo::LoyaltyExtra`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_extra_loyalty(&mut self, slot: L::Slot, player: Seat) -> Result<(), Full> {
        self.remember(slot, Memo::LoyaltyExtra(player))
    }

    /// How many more loyalty abilities of the permanent in `slot` than the rules allow `player`
    /// activated this turn ([`Memo::LoyaltyExtra`]).
    pub fn extra_loyalty_used(&self, slot: L::Slot, player: Seat) -> usize {
        (self.memos.of(Kinds::USED_THIS_TURN).iter())
            .filter(|e| e.slot == slot && matches!(e.memo, Memo::LoyaltyExtra(by) if by == player))
            .count()
    }

    /// Whether the permanent in `slot` was declared as an attacker in the combat phase in
    /// progress ([`ObjectMarks::ATTACKED_THIS_COMBAT`]).
    #[inline]
    pub fn attacked_this_combat(&self, slot: L::Slot) -> bool {
        self.marks(slot).contains(ObjectMarks::ATTACKED_THIS_COMBAT)
    }

    /// Forgets which creatures attacked in the combat phase that is ending
    /// ([`ObjectMarks::ATTACKED_THIS_COMBAT`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_attacked_this_combat(&mut self) {
        for slot in self.marked(ObjectMarks::ATTACKED_THIS_COMBAT).iter() {
            self.unmark(slot, ObjectMarks::ATTACKED_THIS_COMBAT);
        }
    }
}

impl<L: Layout> Memos<L> {
    /// Ends every permanent's saddled status (see [CR 702.171b]): "Once a permanent has become
    /// saddled, it stays saddled until the end of the turn or it leaves the battlefield."
    ///
    /// [CR 702.171b]: https://yawgatog.com/resources/magic-rules/#R702171b
    #[cold]
    #[inline(never)]
    pub(super) fn unsaddle(&mut self) -> Ended {
        let mut done = Ended::default();
        for e in self.entries.as_mut_slice() {
            if let Memo::Marks(marks) = e.memo
                && marks.intersects(ObjectMarks::SADDLED)
            {
                e.memo = Memo::Marks(marks.minus(ObjectMarks::SADDLED));
                done.any = true;
                done.layer_input = true;
            }
        }
        if done.any {
            done = done.and(self.end(|e| !matches!(e.memo, Memo::Marks(m) if m.is_empty())));
        }
        done
    }
}
