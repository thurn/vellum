//! The objects a delayed triggered ability carries across resolutions, and those a "one or more
//! permanents enter" ability triggered on, and the kinds of counters a "one or more counters are
//! put on" ability triggered on.
//! Implements: none. Stores the objects that triggered abilities carry.

mod linked_player;
mod ordered;
mod spell_targets;

use std::hash::{Hash, Hasher};
use std::num::NonZeroU16;

use vellum_card::CounterKind;

use crate::bitboard::Bitboard;
use crate::event::Sink;
use crate::fit::{Misfit, fits_number, room};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::last_known::LastKnown;
use crate::layout::{Layout, Number as _, Queue, Small, UnsignedNumber as _, index};
use crate::relayout::{Relayout, number};
use crate::stack::{AbilityTarget, StackItem};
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
    /// place plus one, so that zero says the entry has left the stack.
    ///
    /// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
    #[must_use]
    pub fn with_stack_entry(mut self, place: usize) -> Self {
        debug_assert!(!self.carries_group() && !self.replicate_paid());
        self.subject = index::<L>(stack_ref::<L>() + self.player().index());
        self.amount = L::Count::saturating_from_usize(place + 1);
        self
    }

    /// The stack entry the trigger names ([`Self::with_stack_entry`]), if it names one.
    #[inline]
    pub fn stack_entry(self) -> Option<AbilityTarget> {
        if !(stack_ref::<L>()..replicated::<L>()).contains(&self.subject.into()) {
            return None;
        }
        Some(match self.amount.to_usize() {
            0 => AbilityTarget::Gone,
            n => AbilityTarget::At(n - 1),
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
        TriggerInfo {
            object: self.object.map(|r| r.relayout()),
            subject: index::<M>(subject_in::<L, M>(self.subject.into())),
            amount: number(self.amount),
        }
    }
}

/// What one row of a carried group is: an object, or a fact that is about no object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cargo<L: Layout> {
    Object(ObjectRef<L>),
    // One variant for every fact: an object's slot has only one value to spare to tell the
    // variants apart by, and a tag of its own would make the row larger.
    Fact(Fact),
}

/// A fact a carried group holds beside or instead of objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fact {
    /// A kind of counter that the event of a "one or more counters are put on" ability put
    /// ([`State::carry_counter_kind`]).
    CounterKind(CounterKind),
    /// A creature type noted for the source of the ability, by its number
    /// ([`State::note_creature_type`]).
    CreatureType(u8),
    /// The low byte of a departed source's last noted life total (see CR 608.2h).
    /// The rest fits in the count that otherwise holds an entrant's X.
    NotedLife(u8),
    /// The player linked to a departed source by its ability (see CR 608.2h).
    LinkedPlayer(Seat),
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

impl<L: Layout> Hash for CarriedObject<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.group.hash(h);
        match self.what {
            // Hashed as it was before a group could hold anything else.
            Cargo::Object(object) => object.hash(h),
            Cargo::Fact(Fact::NotedLife(low)) => low.hash(h),
            Cargo::Fact(Fact::CounterKind(kind)) => kind.hash(h),
            Cargo::Fact(Fact::CreatureType(number)) => number.hash(h),
            Cargo::Fact(Fact::LinkedPlayer(player)) => player.hash(h),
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
                Cargo::Fact(fact) => Cargo::Fact(fact),
            },
        }
    }
}

impl<L: Layout> State<L> {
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
        debug_assert!(self.last_known(departed).is_some());
        let entrant = x.checked_add(L::Count::ONE).ok_or(Full::here())?;
        let group = self.free_group()?;
        self.carried_objects.push(CarriedObject {
            group,
            entrant,
            what: Cargo::Object(departed),
            ..CarriedObject::default()
        })?;
        let info = TriggerInfo {
            subject: group,
            amount,
            ..TriggerInfo::default()
        };
        let result = self.delayed.push(DelayedTrigger { of, info, turn });
        if result.is_err() {
            self.forget_unnamed_carried_objects();
        }
        result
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

    /// `info`, of a "one or more counters are put on" ability, naming `kind` too, a kind of counter
    /// its event put. The first makes a group of its own, and a kind the group has already is not
    /// added again, so "one of each of those kinds" is one counter for each row.
    #[cold]
    #[inline(never)]
    pub fn carry_counter_kind(
        &mut self,
        mut info: TriggerInfo<L>,
        kind: CounterKind,
    ) -> Result<TriggerInfo<L>, Full> {
        if !info.carries_group() {
            info.subject = self.free_group()?;
        } else if self.carries_counter_kind(info, kind) {
            return Ok(info);
        }
        self.carried_objects.push(CarriedObject {
            group: info.subject,
            what: Cargo::Fact(Fact::CounterKind(kind)),
            ..CarriedObject::default()
        })?;
        Ok(info)
    }

    /// Whether the ability with `info` carries `kind` ([`State::carry_counter_kind`]).
    pub fn carries_counter_kind(&self, info: TriggerInfo<L>, kind: CounterKind) -> bool {
        (self.carried_objects.iter()).any(|row| {
            row.group == info.subject && row.what == Cargo::Fact(Fact::CounterKind(kind))
        })
    }

    /// Has `group` hold the creature type with this number, once however often it is added.
    pub(crate) fn carry_creature_type(&mut self, group: L::Index, number: u8) -> Result<(), Full> {
        if self.carries_creature_type(group, number) {
            return Ok(());
        }
        self.carried_objects.push(CarriedObject {
            group,
            what: Cargo::Fact(Fact::CreatureType(number)),
            ..CarriedObject::default()
        })
    }

    /// Whether `group` holds the creature type with this number.
    pub(crate) fn carries_creature_type(&self, group: L::Index, number: u8) -> bool {
        (self.carried_objects.iter())
            .any(|row| row.group == group && row.what == Cargo::Fact(Fact::CreatureType(number)))
    }

    /// All pending copies of a trigger share the last note for the same departed source.
    /// Zigzag encoding gives the same unsigned value in both layouts. Every signed
    /// 16-bit life total fits in the two available bytes in a small game.
    pub(crate) fn carry_life(&mut self, group: L::Index, life: L::Life) -> Result<(), Full> {
        let n = life.to_i64();
        let bits = ((n << 1) ^ (n >> 63)).cast_unsigned();
        let note = CarriedObject {
            group,
            what: Cargo::Fact(Fact::NotedLife(bits.to_le_bytes()[0])),
            entrant: L::Count::try_from_u64(bits >> 8).ok_or_else(Full::here)?,
            ..CarriedObject::default()
        };
        for row in self.carried_objects.as_mut_slice() {
            if row.group == group && matches!(row.what, Cargo::Fact(Fact::NotedLife(_))) {
                *row = note;
                return Ok(());
            }
        }
        self.carried_objects.push(note)
    }

    /// The last note carried by an ability of a permanent that has left.
    pub fn carried_life(&self, info: TriggerInfo<L>) -> Option<L::Life> {
        if !info.carries_group() {
            return None;
        }
        self.carried_objects.iter().find_map(|row| match row.what {
            Cargo::Fact(Fact::NotedLife(low)) if row.group == info.subject => {
                let bits = (row.entrant.to_u64() << 8) | u64::from(low);
                let life = (bits >> 1).cast_signed() ^ -i64::from(low & 1);
                L::Life::try_from_i64(life)
            }
            Cargo::Object(_) | Cargo::Fact(_) => None,
        })
    }

    /// The handle of a group that no row uses.
    pub(crate) fn free_group(&self) -> Result<L::Index, Full> {
        (L::Slot::PLAYERS..stack_ref::<L>())
            .map(index::<L>)
            .find(|&group| !self.carried_objects.iter().any(|row| row.group == group))
            .ok_or(Full::here())
    }

    /// Has each group that holds the token stack `from` hold `to` too, tokens that have just
    /// left that stack for one of their own.
    #[cold]
    #[inline(never)]
    pub(crate) fn carry_split(&mut self, from: L::Slot, to: L::Slot) -> Result<(), Full> {
        let (from, to) = (self.object_ref(from), self.object_ref(to));
        for i in 0..self.carried_objects.len() {
            let row = self.carried_objects.as_slice()[i];
            if row.object() == Some(from) {
                self.carried_objects.push(CarriedObject {
                    what: Cargo::Object(to),
                    ..row
                })?;
            }
        }
        Ok(())
    }

    /// The objects the trigger carries that are still in the same zone and incarnation.
    #[cold]
    #[inline(never)]
    pub fn carried_group(&self, info: TriggerInfo<L>) -> Bitboard<L::Slot> {
        let group = self
            .carried_objects
            .iter()
            .filter(|row| row.group == info.subject)
            .filter_map(CarriedObject::object);
        self.all_exiled_together(self.current_slots(group).collect())
    }

    /// Whether `object` is what one of the objects the ability with `info` carries became in its
    /// next zone move, as a card in exile becomes the spell or the land it is played as (see
    /// [CR 400.7i], and see [CR 400.7h]): "other parts of that effect can find the new object that
    /// card becomes after it moves to the stack as a result of being cast this way." The move
    /// gave it the next incarnation ([`State::moved_ref`]).
    ///
    /// [CR 400.7h]: https://yawgatog.com/resources/magic-rules/#R4007h
    /// [CR 400.7i]: https://yawgatog.com/resources/magic-rules/#R4007i
    #[cold]
    #[inline(never)]
    pub fn carries_as_moved(&self, info: TriggerInfo<L>, object: ObjectRef<L>) -> bool {
        let became = |carried: ObjectRef<L>| {
            carried.slot == object.slot && carried.incarnation.wrapping_add(1) == object.incarnation
        };
        if info.carries_group() {
            (self.carried_objects.iter())
                .any(|row| row.group == info.subject && row.object().is_some_and(became))
        } else {
            info.object.is_some_and(became)
        }
    }

    /// Discards groups whose abilities are gone. Called at priority, after resolution, so
    /// the groups of popped entries are kept while those entries are still resolving, and as an
    /// ability that carries its attackers fails its intervening "if" while nothing resolves.
    #[cold]
    #[inline(never)]
    pub fn forget_unnamed_carried_objects(&mut self) {
        self.carried_objects.retain(|row| {
            let refers = |info: &TriggerInfo<L>| info.subject == row.group;
            self.delayed
                .iter()
                .map(|tr| &tr.info)
                .chain(self.triggers.iter().map(|tr| &tr.info))
                .any(refers)
                || (self.stack.iter()).any(|entry| entry.info().is_some_and(refers))
                // A copy of a countered ability names what the original tapped (see CR 707.10).
                || (self.stack.iter())
                    .chain(self.departed_spells.iter().map(|row| &row.entry))
                    .any(|entry| entry.paid_group() == Some(row.group))
        });
    }

    /// Repairs the stack places that triggered abilities name ([`TriggerInfo::stack_entry`])
    /// after the entry at `place` left the stack, or, with `inserted`, after one was inserted
    /// there. Only triggers on the stack above it and those waiting for it can name it.
    pub fn repair_stack_entries(&mut self, place: usize, inserted: bool) {
        let repair = |info: &mut TriggerInfo<L>| {
            if info.stack_entry().is_some() {
                *info = if inserted {
                    info.after_insertion(place)
                } else {
                    info.after_removal(place)
                };
            }
        };
        let from = if inserted { place + 1 } else { place };
        for entry in self.stack.as_mut_slice().iter_mut().skip(from) {
            if let StackItem::Triggered { info, .. } = &mut entry.item {
                repair(info);
            }
        }
        for waiting in self.triggers.as_mut_slice() {
            repair(&mut waiting.info);
        }
    }

    pub(crate) fn carried_objects_fit<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "the objects carried by delayed abilities",
            self.carried_objects.len(),
            <M::Queue<CarriedObject<M>, CARRIED_OBJECTS> as Queue<CarriedObject<M>>>::CAPACITY,
        )?;
        for row in self.carried_objects.iter() {
            if M::Multiplicity::of(row.left.get()).is_none() {
                return Err(Misfit::TokenStack);
            }
            let quantity = if matches!(row.what, Cargo::Fact(Fact::NotedLife(_))) {
                "the high bits of a carried life total"
            } else {
                "the X of a carried permanent"
            };
            fits_number::<M::Count>(quantity, row.entrant.to_i64())?;
            let group = subject_in::<L, M>(row.group.into());
            if group >= stack_ref::<M>() {
                return Err(Misfit::IndexTooWide { index: group });
            }
            if let Some(object) = row.object()
                && object.slot.to::<M::Slot>().is_none()
            {
                return Err(Misfit::PoolTooSmall {
                    slots: M::Slot::COUNT - M::Slot::POOL,
                });
            }
        }
        Ok(())
    }
}
