//! The objects a delayed triggered ability carries across resolutions, and those a "one or more
//! permanents enter" ability triggered on, and the kinds of counters a "one or more counters are
//! put on" ability triggered on.
//! Implements: none. Stores the objects that triggered abilities carry.

mod damaged_players;
mod facts;
mod linked_player;
mod ordered;
mod printed_card;
mod spell_targets;
mod votes;

pub use votes::VotesBeside;

use std::hash::{Hash, Hasher};
use std::num::NonZeroU16;

use vellum_card::CounterKind;

use crate::bitboard::Bitboard;
use crate::counters::StoredKind;
use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::last_known::LastKnown;
use crate::layout::{Layout, Number as _, Queue, Small, UnsignedNumber as _, index};
use crate::relayout::{Relayout, number};
use crate::stack::AbilityTarget;
use crate::stacks::{StackedSet, TokenMultiplicity};
use crate::state::{AbilityRef, ObjectRef, State, TriggeredAbility};

pub(crate) const CARRIED_OBJECTS: usize = 16;

/// The first of the subject codes a layout reserves for a replicated cast, one per seat, at
/// the top of its index type: 254 and 255 in [`Small`], from 65,530 in [`crate::Large`].
const fn replicated<L: Layout>() -> usize {
    (1 << (8 * size_of::<L::Index>())) - L::Slot::PLAYERS
}

/// The first of the subject codes a layout reserves for a trigger whose amount is the place
/// of a stack entry, one per seat, just below the replicated codes: 252 and 253 in [`Small`].
/// Every code from here up is reserved, and group handles stay below it.
const fn stack_ref<L: Layout>() -> usize {
    replicated::<L>() - L::Slot::PLAYERS
}

/// Subject `subject` of layout `L` as layout `M`'s code for the same seat, reserved code or
/// carried group. Groups are numbered from the first code past the seats, so a group keeps
/// its place in the order when the number of seats changes.
fn subject_in<L: Layout, M: Layout>(subject: usize) -> usize {
    let seats = L::Slot::PLAYERS;
    if subject < seats {
        subject
    } else if subject >= replicated::<L>() {
        replicated::<M>() + (subject - replicated::<L>())
    } else if subject >= stack_ref::<L>() {
        stack_ref::<M>() + (subject - stack_ref::<L>())
    } else {
        subject - seats + M::Slot::PLAYERS
    }
}

/// An ability waiting for its trigger event. Its turn restriction occupies the space that
/// a queued [`crate::state::PendingTrigger`] uses to record captured wording.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DelayedTrigger<L: Layout = Small> {
    pub of: AbilityRef<L, TriggeredAbility>,
    pub info: TriggerInfo<L>,
    /// The only turn in which the event can fire this ability, if specified. For one that waits
    /// for its controller's next turn, the earliest turn that may be it.
    pub turn: Option<NonZeroU16>,
}

impl<L: Layout> DelayedTrigger<L> {
    /// Its source and the object the ability carries, if any.
    pub fn object_references(&self) -> impl Iterator<Item = ObjectRef<L>> {
        [self.of.source, self.info.object].into_iter().flatten()
    }
}

impl<L: Layout> Relayout for DelayedTrigger<L> {
    type In<M: Layout> = DelayedTrigger<M>;

    fn relayout<M: Layout>(&self) -> DelayedTrigger<M> {
        DelayedTrigger {
            of: self.of.relayout(),
            info: self.info.relayout(),
            turn: self.turn,
        }
    }
}

/// What a triggered ability triggered on: the object and player the event involved, and an
/// amount. A delayed ability can instead carry a group of objects to use when it resolves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerInfo<L: Layout = Small> {
    pub object: Option<ObjectRef<L>>,
    /// The seat of the player involved, a reserved seat code for a replicated cast or a named
    /// stack entry, or the handle of a carried group. Seats come first, the reserved codes are
    /// the top two [`SlotId::PLAYERS`] values of the index type, and group handles are the
    /// values between. A trigger that carries a group has no player from the event.
    pub subject: L::Index,
    /// The event's amount, the chapter number for a Saga chapter trigger, or the
    /// number of resolutions this turn for a trigger that counts them.
    pub amount: L::Count,
}

// Every stack entry and waiting trigger holds one, so a new trigger says which of the object,
// player and amount it fills rather than adding a field.
const _: () = assert!(size_of::<TriggerInfo<crate::layout::Small>>() == 6);

impl<L: Layout> TriggerInfo<L> {
    #[inline]
    pub fn new(object: Option<ObjectRef<L>>, player: Seat, amount: L::Count) -> Self {
        Self {
            object,
            subject: index::<L>(player.index()),
            amount,
        }
    }

    /// The info of an ability that triggered on one die, whose result keeps its sign
    /// ([`vellum_card::Amount::DieResult`]; see CR 706.2). The amount has no sign of its own, so it
    /// holds 0, -1, 1, -2, 2 and so on as 0, 1, 2, 3, 4, which every layout reads alike. [`Full`]
    /// for a result past what the layout holds this way.
    pub fn of_die(
        object: Option<ObjectRef<L>>,
        player: Seat,
        result: i64,
    ) -> Result<Self, crate::fixed::Full> {
        let doubled = result.checked_mul(2).ok_or(crate::fixed::Full::here())?;
        let kept = if result < 0 { -(doubled + 1) } else { doubled };
        let amount = L::Count::try_from_i64(kept).ok_or(crate::fixed::Full::here())?;
        Ok(Self::new(object, player, amount))
    }

    /// The result [`TriggerInfo::of_die`] was given.
    pub fn die_result(self) -> i64 {
        let kept = self.amount.to_i64();
        if kept % 2 == 0 {
            kept / 2
        } else {
            -(kept / 2) - 1
        }
    }

    #[inline]
    pub fn player(self) -> Seat {
        let subject = Into::<usize>::into(self.subject);
        if subject < L::Slot::PLAYERS {
            Seat::ALL[subject]
        } else if let Some(seat) = subject.checked_sub(replicated::<L>()) {
            Seat::ALL[seat]
        } else if let Some(seat) = subject.checked_sub(stack_ref::<L>()) {
            Seat::ALL[seat]
        } else {
            Seat::P0
        }
    }

    /// Records that this ability triggered on its source's cast with replicate paid
    /// (see [CR 702.56a](https://yawgatog.com/resources/magic-rules/#R70256a)):
    /// "When you cast this spell, if a replicate cost was paid for it, copy it for each time
    /// its replicate cost was paid."
    #[must_use]
    pub fn with_replicate_paid(mut self) -> Self {
        debug_assert!(!self.carries_group());
        self.subject = index::<L>(replicated::<L>() + self.player().index());
        self
    }

    #[inline]
    pub fn replicate_paid(self) -> bool {
        Into::<usize>::into(self.subject) >= replicated::<L>()
    }

    #[inline]
    pub fn carries_group(self) -> bool {
        (L::Slot::PLAYERS..stack_ref::<L>()).contains(&self.subject.into())
    }

    /// Records the place, counted from the bottom, of the stack entry the trigger names, as a
    /// ward trigger names the spell or ability that targeted its permanent. A stack ability is
    /// no object, so it is known by its place (see [CR 113.7a]): "Once activated or triggered,
    /// an ability exists on the stack independently of its source." The amount holds the
    /// place plus one, so that zero says the entry has left the stack without a kept snapshot,
    /// values above [`Self::departed_limit`] counting down from [`Self::unplaced`] name a row
    /// of [`State::departed_spells`](crate::State::departed_spells), and [`Self::unplaced`]
    /// says the entry has no place yet.
    ///
    /// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
    #[must_use]
    pub fn with_stack_entry(mut self, place: usize) -> Self {
        debug_assert!(!self.carries_group() && !self.replicate_paid());
        debug_assert!(place < Self::departed_limit());
        self.subject = index::<L>(stack_ref::<L>() + self.player().index());
        self.amount = L::Count::saturating_from_usize(place + 1);
        self
    }

    /// The amount of a trigger that will name a stack entry which has no place yet: more than any
    /// place of the layout.
    #[inline]
    pub(super) fn unplaced() -> L::Count {
        L::Count::saturating_from_usize(usize::MAX)
    }

    /// Records that the trigger names the ability it waits behind among [`State::triggers`]
    /// ([`PendingTrigger::hearing`]), which has no place on the stack yet.
    ///
    /// [`State::triggers`]: crate::State::triggers
    /// [`PendingTrigger::hearing`]: crate::state::PendingTrigger::hearing
    #[must_use]
    pub fn awaiting_stack_entry(mut self) -> Self {
        debug_assert!(!self.carries_group() && !self.replicate_paid());
        self.subject = index::<L>(stack_ref::<L>() + self.player().index());
        self.amount = Self::unplaced();
        self
    }

    /// Whether the trigger names an ability that is not on the stack yet
    /// ([`Self::awaiting_stack_entry`]).
    #[inline]
    pub fn awaits_stack_entry(self) -> bool {
        self.amount == Self::unplaced()
            && (stack_ref::<L>()..replicated::<L>()).contains(&self.subject.into())
    }

    /// Records that the trigger names a mana ability, which never was on the stack (see CR
    /// 605.3b), and which [`State::departed_ability`](crate::State::departed_ability) finds by its
    /// source.
    #[must_use]
    pub fn with_ability_off_stack(self) -> Self {
        Self {
            amount: L::Count::ZERO,
            ..self.with_stack_entry(0)
        }
    }

    /// The stack entry the trigger names ([`Self::with_stack_entry`]), if it names one.
    #[inline]
    pub fn stack_entry(self) -> Option<AbilityTarget> {
        if !(stack_ref::<L>()..replicated::<L>()).contains(&self.subject.into()) {
            return None;
        }
        if self.amount == Self::unplaced() {
            return None;
        }
        let n = self.amount.to_usize();
        Some(if n == 0 || n > Self::departed_limit() {
            AbilityTarget::Gone
        } else {
            AbilityTarget::At(n - 1)
        })
    }

    /// The same trigger after the entry at `removed` left the stack from below the top, with
    /// the arithmetic of [`crate::stack::Target`]'s: a named entry that left is gone, and one
    /// above it is one place lower.
    #[inline]
    #[must_use]
    pub fn after_removal(mut self, removed: usize) -> Self {
        match self.stack_entry() {
            Some(AbilityTarget::At(place)) if place == removed => self.amount = L::Count::ZERO,
            Some(AbilityTarget::At(place)) if place > removed => {
                self.amount = L::Count::saturating_from_usize(place);
            }
            _ => {}
        }
        self
    }

    /// The same trigger after an entry was inserted at `at`: a named entry at or above that
    /// place is one place higher.
    #[inline]
    #[must_use]
    pub fn after_insertion(mut self, at: usize) -> Self {
        if let Some(AbilityTarget::At(place)) = self.stack_entry()
            && place >= at
        {
            self.amount = L::Count::saturating_from_usize(place + 2);
        }
        self
    }
}

impl<L: Layout> Hash for TriggerInfo<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.object.hash(h);
        self.player().hash(h);
        self.amount.hash(h);
        if Into::<usize>::into(self.subject) >= L::Slot::PLAYERS {
            self.subject.hash(h);
        }
    }
}

impl<L: Layout> Relayout for TriggerInfo<L> {
    type In<M: Layout> = TriggerInfo<M>;

    fn relayout<M: Layout>(&self) -> TriggerInfo<M> {
        let out = TriggerInfo {
            object: self.object.map(|r| r.relayout()),
            subject: index::<M>(subject_in::<L, M>(self.subject.into())),
            amount: M::Count::ZERO,
        };
        if self.awaits_stack_entry() {
            out.awaiting_stack_entry()
        } else if let Some(row) = self.departed_row() {
            out.with_departed_row(row)
        } else {
            TriggerInfo {
                amount: number(self.amount),
                ..out
            }
        }
    }
}

/// What one row of a carried group is: an object, or a fact that is about no object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cargo<L: Layout> {
    Object(ObjectRef<L>),
    // One variant for every fact: an object's slot has only one value to spare to tell the
    // variants apart by, and a tag of its own would make the row larger.
    Fact(Fact<L>),
}

/// A fact a carried group holds beside or instead of objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fact<L: Layout> {
    /// A kind of counter that the event of a "one or more counters are put on" ability put
    /// ([`State::carry_counter_kind`]).
    CounterKind(StoredKind<L>),
    /// A creature type noted for the source of the ability, by its number
    /// ([`State::note_creature_type`]).
    CreatureType(u8),
    /// The low byte of a departed source's last noted life total (see CR 608.2h).
    /// The rest fits in the count that otherwise holds an entrant's X.
    NotedLife(u8),
    /// The player linked to a departed source by its ability (see CR 608.2h).
    LinkedPlayer(Seat),
    /// A player dealt damage in the event of an ability on "one or more" sources that damage "one
    /// or more" players ([`State::carry_damaged_player`]).
    DamagedPlayer(Seat),
    /// The players who cast a vote for a choice that this player voted for too
    /// ([`State::carry_votes`]), as the bits of a set in the count that otherwise holds an
    /// entrant's X.
    VotedAlike(Seat),
    /// The players who cast a vote for a choice that this player didn't vote for, held as those of
    /// [`Fact::VotedAlike`] are.
    VotedApart(Seat),
    /// The low byte of a carried printed card's game index; the high bits sit in `entrant`.
    PrintedCard(u8),
}

impl<L: Layout> Fact<L> {
    fn relayout<M: Layout>(self) -> Fact<M> {
        match self {
            Fact::CounterKind(kind) => Fact::CounterKind(kind.relayout()),
            Fact::CreatureType(number) => Fact::CreatureType(number),
            Fact::NotedLife(low) => Fact::NotedLife(low),
            Fact::LinkedPlayer(player) => Fact::LinkedPlayer(player),
            Fact::DamagedPlayer(player) => Fact::DamagedPlayer(player),
            Fact::VotedAlike(player) => Fact::VotedAlike(player),
            Fact::VotedApart(player) => Fact::VotedApart(player),
            Fact::PrintedCard(low) => Fact::PrintedCard(low),
        }
    }
}

impl<L: Layout> Default for Cargo<L> {
    fn default() -> Self {
        Self::Object(ObjectRef::default())
    }
}

/// One member of a carried group. The same group follows the trigger from the delayed
/// queue to the waiting queue to the stack. Copies of the ability refer to the same group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CarriedObject<L: Layout> {
    pub(crate) group: L::Index,
    /// For a permanent a "one or more permanents enter" ability carries
    /// ([`State::carry_entrants`]), or one that had left as a delayed ability was made to copy it
    /// ([`State::delay_trigger_on_departed`]), one more than the X it remembers, which is the size
    /// of an X/X token and part of what a copy of it takes (see CR 707.2) even once it has left. 0
    /// for an object any other ability carries. A life note uses this for its high bits.
    pub(crate) entrant: L::Count,
    /// How many tokens an entrant that was a stack of them was as it left or phased out whole.
    /// Tokens that leave the stack by themselves get a row of their own ([`State::carry_split`]).
    pub(crate) left: L::Multiplicity,
    pub(crate) what: Cargo<L>,
}

// A state holds a queue of them, so a fact is kept in the room of an object.
const _: () = assert!(size_of::<CarriedObject<crate::layout::Small>>() == 6);

impl<L: Layout> CarriedObject<L> {
    /// The object carried, or `None` for a fact.
    pub(crate) fn object(&self) -> Option<ObjectRef<L>> {
        match self.what {
            Cargo::Object(object) => Some(object),
            Cargo::Fact(_) => None,
        }
    }

    /// The X of an entrant or of an object carried once it had left, or `None` for any other.
    fn entrant_x(&self) -> Option<L::Count> {
        self.entrant.checked_sub(L::Count::ONE)
    }
}

impl<L: Layout> CarriedObject<L> {
    /// Whether the row says that the ability carries counters of `kind`.
    fn is_of_kind(&self, kind: CounterKind) -> bool {
        matches!(self.what, Cargo::Fact(Fact::CounterKind(held)) if held.get() == kind)
    }
}

impl<L: Layout> Hash for CarriedObject<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.group.hash(h);
        match self.what {
            // Hashed as it was before a group could hold anything else.
            Cargo::Object(object) => object.hash(h),
            Cargo::Fact(Fact::NotedLife(low) | Fact::PrintedCard(low)) => low.hash(h),
            Cargo::Fact(Fact::CounterKind(kind)) => kind.hash(h),
            Cargo::Fact(Fact::CreatureType(number)) => number.hash(h),
            Cargo::Fact(Fact::LinkedPlayer(player) | Fact::DamagedPlayer(player)) => player.hash(h),
            Cargo::Fact(Fact::VotedAlike(player)) => (player, 0_u8).hash(h),
            Cargo::Fact(Fact::VotedApart(player)) => (player, 1_u8).hash(h),
        }
        // Hashed only for an entrant, so any other group hashes as it did before.
        if !self.entrant.is_zero() {
            self.entrant.hash(h);
        }
        if self.left.get() > 1 {
            self.left.hash(h);
        }
    }
}

impl<L: Layout> Relayout for CarriedObject<L> {
    type In<M: Layout> = CarriedObject<M>;

    fn relayout<M: Layout>(&self) -> CarriedObject<M> {
        CarriedObject {
            group: index::<M>(subject_in::<L, M>(self.group.into())),
            entrant: number(self.entrant),
            left: M::Multiplicity::of(self.left.get()).expect("checked by `carried_objects_fit`"),
            what: match self.what {
                Cargo::Object(object) => Cargo::Object(object.relayout()),
                Cargo::Fact(fact) => Cargo::Fact(fact.relayout()),
            },
        }
    }
}

impl<L: Layout> State<L> {
    /// Adds `amount` to the number that a waiting delayed ability `of` about `object` carries,
    /// and says whether one was waiting. A shield that prevents damage several times keeps its
    /// total this way for the one ability that reads it (see [CR 603.7]).
    ///
    /// [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
    pub fn add_to_delayed(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        object: ObjectRef<L>,
        amount: L::Count,
    ) -> Result<bool, Full> {
        let waiting = (self.delayed.as_mut_slice().iter_mut())
            .find(|d| d.of == of && d.info.object == Some(object));
        let Some(waiting) = waiting else {
            return Ok(false);
        };
        waiting.info.amount = (waiting.info.amount.checked_add(amount)).ok_or_else(Full::here)?;
        Ok(true)
    }

    /// Creates one delayed ability and captures the current incarnation of every given object.
    /// See [CR 603.7]: "An effect may create a delayed triggered ability that can do something
    /// at a later time." See [CR 603.7c]: "A delayed triggered ability that refers to a
    /// particular object still affects it even if the object changes characteristics."
    ///
    /// [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
    /// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
    #[inline]
    pub fn delay_trigger(
        &mut self,
        sink: &mut Sink<L>,
        of: AbilityRef<L, TriggeredAbility>,
        amount: L::Count,
        mut objects: Bitboard<L::Slot>,
        turn: Option<NonZeroU16>,
    ) -> Result<(), Full> {
        if L::Multiplicity::SUPPORTED && self.stacked.intersects(objects) {
            // A delayed ability must follow each token's own identity if its former
            // stackmates move or change (see CR 603.7c).
            for slot in (self.stacked.as_bitboard() & objects).iter() {
                while self.multiplicity(slot) > 1 {
                    objects.insert(self.split_token_stack(sink, slot, 1)?);
                }
            }
        }
        let mut trigger = DelayedTrigger {
            of,
            info: TriggerInfo {
                amount,
                ..TriggerInfo::default()
            },
            turn,
        };
        trigger.info = self.carry(trigger.info, objects)?;
        let result = self.delayed.push(trigger);
        if result.is_err() {
            self.forget_unnamed_carried_objects();
        }
        result
    }

    /// Creates one delayed ability that carries `departed`, an object that has left the
    /// battlefield, to read as it last existed there (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information." An attachment remembers its host by reference alone. A copy needs
    /// the host's last-known row and its X, as for [`State::departed_entrants`].
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub fn delay_trigger_on_departed(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        amount: L::Count,
        (departed, x): (ObjectRef<L>, Option<L::Count>),
        turn: Option<NonZeroU16>,
    ) -> Result<(), Full> {
        let Some(x) = x else {
            let info = TriggerInfo {
                object: Some(departed),
                amount,
                ..TriggerInfo::default()
            };
            return self.delayed.push(DelayedTrigger { of, info, turn });
        };
        let info = TriggerInfo {
            amount,
            ..TriggerInfo::default()
        };
        let info = self.carry_departed(info, &[(departed, x)])?;
        let result = self.delayed.push(DelayedTrigger { of, info, turn });
        if result.is_err() {
            self.forget_unnamed_carried_objects();
        }
        result
    }

    /// `info` naming `departed`, permanents that have left the battlefield, each with the X it
    /// remembered, as a group of their own. The ability reads them as they last existed there
    /// ([`State::departed_entrants`], see CR 608.2h), so each has its last-known row by now.
    #[cold]
    #[inline(never)]
    pub fn carry_departed(
        &mut self,
        mut info: TriggerInfo<L>,
        departed: &[(ObjectRef<L>, L::Count)],
    ) -> Result<TriggerInfo<L>, Full> {
        let group = self.free_group()?;
        for &(object, x) in departed {
            debug_assert!(self.last_known(object).is_some());
            self.carried_objects.push(CarriedObject {
                group,
                entrant: x.checked_add(L::Count::ONE).ok_or(Full::here())?,
                what: Cargo::Object(object),
                ..CarriedObject::default()
            })?;
        }
        info.subject = group;
        Ok(info)
    }

    /// Creates one delayed ability that waits for damage dealt to `player`, the player its
    /// instruction named: "whenever a creature you control deals combat damage to that player
    /// this turn" ([`vellum_card::Effect::GrantTrigger`]).
    #[cold]
    #[inline(never)]
    pub fn delay_trigger_about(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        player: Seat,
    ) -> Result<(), Full> {
        self.delay_trigger_carrying_player(of, None, player, L::Count::ZERO, None)
    }

    /// [`State::delay_trigger`] for an ability that names a player, in the place of an object as
    /// "that player or planeswalker" does, or beside the card `object`.
    #[cold]
    #[inline(never)]
    pub fn delay_trigger_carrying_player(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        object: Option<ObjectRef<L>>,
        player: Seat,
        amount: L::Count,
        turn: Option<NonZeroU16>,
    ) -> Result<(), Full> {
        let info = TriggerInfo::new(object, player, amount);
        self.delayed.push(DelayedTrigger { of, info, turn })
    }

    /// [`State::delay_trigger`] of an ability that carries `player` too, for a step of a turn of
    /// theirs that is still to begin ([`vellum_card::Trigger::during_their_next_turn`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if there is no room for it.
    #[cold]
    #[inline(never)]
    pub fn delay_trigger_in_turn_of(
        &mut self,
        sink: &mut Sink<L>,
        of: AbilityRef<L, TriggeredAbility>,
        objects: Bitboard<L::Slot>,
        player: Seat,
    ) -> Result<(), Full> {
        self.delay_trigger(sink, of, L::Count::default(), objects, None)?;
        let made = (self.delayed.as_mut_slice().last_mut()).expect("the ability just made");
        if made.info.carries_group() {
            // The group's handle has the player's place.
            let group = made.info.subject;
            return self.carry_linked_player(group, player);
        }
        made.info.subject = index::<L>(player.index());
        Ok(())
    }

    /// The player that the delayed ability with `info` carries, alone or beside a group of objects.
    pub fn delayed_player(&self, info: TriggerInfo<L>) -> Seat {
        self.carried_linked_player(info).unwrap_or(info.player())
    }

    /// `info` naming `objects`, what a delayed or reflexive triggered ability carries: one
    /// object in the info itself, or several as a group of their own, which lasts while some
    /// ability names it ([`State::forget_unnamed_carried_objects`]).
    #[cold]
    #[inline(never)]
    pub fn carry(
        &mut self,
        mut info: TriggerInfo<L>,
        objects: Bitboard<L::Slot>,
    ) -> Result<TriggerInfo<L>, Full> {
        let mut slots = objects.iter();
        let Some(slot) = slots.next() else {
            return Ok(info);
        };
        // One token of a stack could still leave it, so a stack is a group ([`State::carry_split`]).
        if slots.next().is_none() && self.multiplicity(slot) == 1 {
            info.object = Some(self.object_ref(slot));
            return Ok(info);
        }
        let group = self.free_group()?;
        info.subject = group;
        let previous_len = self.carried_objects.len();
        let added = objects.iter().try_for_each(|slot| {
            self.carried_objects.push(CarriedObject {
                group,
                what: Cargo::Object(self.object_ref(slot)),
                ..CarriedObject::default()
            })
        });
        if added.is_err() {
            while self.carried_objects.len() > previous_len {
                self.carried_objects.pop();
            }
        }
        added.map(|()| info)
    }

    /// `info` naming `object` beside the object it triggered on, as a group of its own even when
    /// it is alone: the planeswalker that the attacking creature it triggered on attacks. The
    /// handle of the group takes the place of the event's player, whose seat number becomes the
    /// amount. Abilities that carry the same object share its group, so that nothing tells two
    /// triggers of like attackers of one planeswalker apart.
    #[cold]
    #[inline(never)]
    pub fn carry_attacked(
        &mut self,
        mut info: TriggerInfo<L>,
        object: L::Slot,
    ) -> Result<TriggerInfo<L>, Full> {
        let alone = |group| CarriedObject {
            group,
            what: Cargo::Object(self.object_ref(object)),
            ..CarriedObject::default()
        };
        let rows = self.carried_objects.as_slice();
        let shared = rows.iter().map(|row| row.group).find(|&group| {
            (rows.iter().filter(|row| row.group == group)).eq(std::iter::once(&alone(group)))
        });
        let group = if let Some(group) = shared {
            group
        } else {
            let group = self.free_group()?;
            let row = alone(group);
            self.carried_objects.push(row)?;
            group
        };
        info.amount = L::Count::saturating_from_usize(info.player().index());
        info.subject = group;
        Ok(info)
    }

    /// `info`, of a "one or more permanents enter" ability, naming `entrants`, all the permanents
    /// it triggered on, as a group of their own even when there is one. Each keeps its X beside
    /// it, and its last known information from the moment it leaves or phases out
    /// ([`State::record_departing_sources`]). A stack of tokens is carried as one: splitting it
    /// would hide its tokens from the effect that is still creating them, and could need more
    /// slots than the game has.
    #[cold]
    #[inline(never)]
    pub fn carry_entrants(
        &mut self,
        mut info: TriggerInfo<L>,
        entrants: Bitboard<L::Slot>,
    ) -> Result<TriggerInfo<L>, Full> {
        let group = self.free_group()?;
        for slot in entrants.iter() {
            let x = self.x_of(slot);
            self.carried_objects.push(CarriedObject {
                group,
                entrant: x.checked_add(L::Count::ONE).ok_or(Full::here())?,
                what: Cargo::Object(self.object_ref(slot)),
                ..CarriedObject::default()
            })?;
        }
        info.subject = group;
        Ok(info)
    }

    /// `info`, of a "one or more ... are put into exile" ability that triggers before they move,
    /// naming the object each card in `arriving` becomes there ([`State::moved_ref`], see
    /// CR 400.7e), as a group of their own even when there is one. With none, what the ability
    /// carries is what `info` names, which is gone once it has moved.
    #[cold]
    #[inline(never)]
    pub fn carry_arriving(
        &mut self,
        mut info: TriggerInfo<L>,
        arriving: Bitboard<L::Slot>,
    ) -> Result<TriggerInfo<L>, Full> {
        if arriving.is_empty() {
            return Ok(info);
        }
        let group = self.free_group()?;
        for slot in arriving.iter() {
            self.carried_objects.push(CarriedObject {
                group,
                what: Cargo::Object(self.moved_ref(slot)),
                ..CarriedObject::default()
            })?;
        }
        info.subject = group;
        Ok(info)
    }

    /// Whether a "one or more permanents enter" ability carries `object`
    /// ([`State::carry_entrants`]).
    pub(crate) fn carries_entrant(&self, object: ObjectRef<L>) -> bool {
        (self.carried_objects.iter())
            .any(|row| row.object() == Some(object) && !row.entrant.is_zero())
    }

    /// Notes how many tokens `object`, an entrant about to leave or phase out, is.
    pub(crate) fn note_entrant_leaving(&mut self, object: ObjectRef<L>) {
        if L::Multiplicity::SUPPORTED {
            let left = self.object(object.slot).multiplicity;
            for row in self.carried_objects.as_mut_slice() {
                if row.object() == Some(object) {
                    row.left = left;
                }
            }
        }
    }

    /// The entrants the ability with `info` carries that have left the battlefield or phased out
    /// since, in the order they are carried: what each was as it did, its X, and how many tokens
    /// it was (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub fn departed_entrants(
        &self,
        info: TriggerInfo<L>,
    ) -> impl Iterator<Item = (&LastKnown<L>, L::Count, u64)> {
        self.carried_objects
            .iter()
            .filter(move |row| row.group == info.subject)
            .filter_map(|row| {
                let object = row.object()?;
                if self.permanent(object).is_some() {
                    return None;
                }
                let known = self.last_known(object)?;
                Some((known, row.entrant_x()?, row.left.get()))
            })
    }

    /// `info`, whose object is what its event happened to, naming `beside` too, the other object
    /// of the event: the Aura or Equipment that became attached to that object. It is carried as
    /// a group of its own, even alone, because the info holds one object.
    #[cold]
    #[inline(never)]
    pub fn carry_beside(
        &mut self,
        mut info: TriggerInfo<L>,
        beside: ObjectRef<L>,
    ) -> Result<TriggerInfo<L>, Full> {
        let group = self.free_group()?;
        info.subject = group;
        self.carried_objects.push(CarriedObject {
            group,
            what: Cargo::Object(beside),
            ..CarriedObject::default()
        })?;
        Ok(info)
    }
}
