//! The counters on an object, each kind with its own count.
//!
//! see [CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221): "Counters with the same
//! name or description are interchangeable." The kinds are the vocabulary's list
//! (`vellum_card::counter_kinds`), and an object has any number of them at once.
//!
//! The three kinds the rules themselves read are fields of the object ([`Counters`]): +1/+1
//! and -1/-1, which the layers apply to every creature (see CR 613.4c), and loyalty, which every
//! planeswalker has (see CR 306.5b). Every other kind is a row of a table keyed by object and
//! kind ([`CounterTable`]), since 255 objects cannot each carry a field for every kind. The
//! rules never see the difference: [`State::add_counters`], [`State::remove_counters`] and
//! [`State::counters_of`] take any kind.
//!
//! A row ends as its count reaches 0, and as its object leaves its zone, with everything
//! else stored about it
//! ([CR 122.2](https://yawgatog.com/resources/magic-rules/#R1222): "Counters on an object
//! are not retained if that object moves from one zone to another. The counters are not
//! 'removed'; they simply cease to exist."). The zone move pays for the table the bit test
//! of the keyed slots it pays for every store.
//!
//! Implements: CR 122.2

use vellum_card::{CounterKind, counter_kinds};

use crate::bitboard::Bitboard;
use crate::event::{CounterAction, Event};
use crate::fit::{Misfit, fits_number, room};
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::invariants::{At, Violation, check};
use crate::layout::{Layout, Number, Queue, Small};
use crate::object::ObjectRef;
use crate::observation::Observation;
use crate::reference::Current;
use crate::relayout::{Relayout, number, queue, slot};
use crate::state::{State, Zone};
use crate::store::{Duration, Ended, Store};
use crate::table::GameTable;

/// The rows a [`Small`] game holds at once. One past it stalls the game into
/// [`crate::Large`], whose table grows.
pub const COUNTERS: usize = 32;

/// The counters of the kinds the rules themselves read, which an object keeps in fields.
/// Every other kind is a row of the [`CounterTable`]; [`State::counters_of`] and
/// [`State::counters`] answer for any kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Counters<L: Layout = Small> {
    /// See [CR 613.4c](https://yawgatog.com/resources/magic-rules/#R6134c): "Effects and
    /// counters that modify power and/or toughness (but don't set power and/or toughness to
    /// a specific number or value) are applied."
    pub plus_one: L::Count,
    pub minus_one: L::Count,
    /// See [CR 306.5c](https://yawgatog.com/resources/magic-rules/#R3065c): "The loyalty of a
    /// planeswalker on the battlefield is equal to the number of loyalty counters on it."
    pub loyalty: L::Count,
}

impl<L: Layout> Counters<L> {
    pub(crate) const NONE: Counters<L> = Counters {
        plus_one: L::Count::ZERO,
        minus_one: L::Count::ZERO,
        loyalty: L::Count::ZERO,
    };

    /// The count of a kind kept in a field. Other kinds are kept in the table.
    #[inline]
    fn field(mut self, kind: CounterKind) -> Option<L::Count> {
        self.field_mut(kind).copied()
    }

    /// Whether the three counter fields fit layout `M`.
    pub(crate) fn fits<M: Layout>(self) -> Result<(), Misfit> {
        fits_number::<M::Count>("+1/+1 counters", self.plus_one.to_i64())?;
        fits_number::<M::Count>("-1/-1 counters", self.minus_one.to_i64())?;
        fits_number::<M::Count>("loyalty counters", self.loyalty.to_i64())
    }

    /// These counters in layout `M`.
    pub(crate) fn relayout<M: Layout>(self) -> Counters<M> {
        Counters {
            plus_one: number(self.plus_one),
            minus_one: number(self.minus_one),
            loyalty: number(self.loyalty),
        }
    }
}

// Only these three kinds have fields. New kinds from the catalog use the table.
macro_rules! counter_field {
    ($counters:ident, PlusOne) => {
        Some(&mut $counters.plus_one)
    };
    ($counters:ident, MinusOne) => {
        Some(&mut $counters.minus_one)
    };
    ($counters:ident, Loyalty) => {
        Some(&mut $counters.loyalty)
    };
    ($counters:ident, $other:ident) => {
        None
    };
}

macro_rules! counter_fields {
    ($($(#[$doc:meta])* $kind:ident = $name:literal),* $(,)?) => {
        impl<L: Layout> Counters<L> {
            fn field_mut(&mut self, kind: CounterKind) -> Option<&mut L::Count> {
                match kind {
                    $(CounterKind::$kind => counter_field!(self, $kind)),*
                }
            }
        }
    };
}

counter_kinds!(counter_fields);

/// A row: the counters of one kind on the object now in a slot. Never 0 of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row<L: Layout = Small> {
    slot: L::Slot,
    kind: CounterKind,
    count: L::Count,
    timestamp: u16,
}

/// Only keyword counters are ordered in their layer. Other kinds need no timestamp.
const NO_TIMESTAMP: u16 = u16::MAX;

impl<L: Layout> std::hash::Hash for Row<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.slot.hash(h);
        self.kind.hash(h);
        self.count.hash(h);
        if self.timestamp != NO_TIMESTAMP {
            self.timestamp.hash(h);
        }
    }
}

impl<L: Layout> Default for Row<L> {
    fn default() -> Self {
        Row {
            slot: L::Slot::default(),
            kind: CounterKind::ALL[0],
            count: L::Count::ZERO,
            timestamp: NO_TIMESTAMP,
        }
    }
}

/// The table of the counters no object keeps in a field: a row for each kind on each
/// object, in the order the first counter of the kind was put there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CounterTable<L: Layout = Small> {
    rows: L::Queue<Row<L>, COUNTERS>,
}

impl Copy for CounterTable<Small> {}

/// A row is 6 bytes in [`Small`] and the table at most 200: the state's room (the crate's
/// contract, "Stores") counts on it.
const _: () = assert!(size_of::<Row<Small>>() == 6 && size_of::<CounterTable<Small>>() <= 200);

impl<L: Layout> CounterTable<L> {
    /// Live timestamps, for renumbering alongside those of other layer 6 changes.
    pub(crate) fn timestamps_mut(&mut self) -> impl Iterator<Item = &mut u16> {
        self.rows
            .as_mut_slice()
            .iter_mut()
            .filter(|row| row.timestamp != NO_TIMESTAMP)
            .map(|row| &mut row.timestamp)
    }

    /// Copies every counter row belonging to `from` onto `to`, returning whether any existed.
    pub(crate) fn clone_slot(&mut self, from: L::Slot, to: L::Slot) -> Result<bool, Full> {
        let len = self.rows.len();
        let mut copied = false;
        for i in 0..len {
            let mut row = self.rows.as_slice()[i];
            if row.slot == from {
                row.slot = to;
                self.rows.push(row)?;
                copied = true;
            }
        }
        Ok(copied)
    }
}

impl<L: Layout> std::hash::Hash for CounterTable<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.rows.hash(h);
    }
}

impl<L: Layout> Store<L> for CounterTable<L> {
    fn empty() -> Self {
        CounterTable {
            rows: Default::default(),
        }
    }

    fn keys(&self) -> Bitboard<L::Slot> {
        self.rows.iter().map(|row| row.slot).collect()
    }

    /// None: a row is a count of one kind of counter on one object.
    #[inline]
    fn names(&self) -> Bitboard<L::Slot> {
        Bitboard::EMPTY
    }

    /// No layer input ends here: the layers read the counters of permanents alone, and a
    /// permanent that ends has left the battlefield, which marks their results stale.
    fn forget(&mut self, slot: L::Slot) -> Ended {
        let before = self.rows.len();
        self.rows.retain(|row| row.slot != slot);
        Ended {
            any: self.rows.len() != before,
            layer_input: false,
            copy: false,
        }
    }

    /// Nothing: counters stay until they are removed or their object ends.
    #[inline]
    fn expire(&mut self, _: Duration) -> Ended {
        Ended::default()
    }

    fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "the counters",
            self.rows.len(),
            <M::Queue<Row<M>, COUNTERS> as Queue<_>>::CAPACITY,
        )?;
        for row in self.rows.iter() {
            fits_number::<M::Count>("counters", row.count.to_i64())?;
        }
        Ok(())
    }

    fn check(&self, s: &State<L>, _: &GameTable) -> Result<(), Violation> {
        for (i, row) in self.rows.iter().enumerate() {
            let at = Some(At::Slot(row.slot.index()));
            check(row.count > L::Count::ZERO, "a row of no counters", at)?;
            check(
                Counters::<L>::NONE.field(row.kind).is_none(),
                "a row of a kind of counter the object keeps in a field",
                at,
            )?;
            check(
                s.object(row.slot).zone != Zone::Nowhere,
                "counters on an object in no zone",
                at,
            )?;
            let again = |earlier: &Row<L>| earlier.slot == row.slot && earlier.kind == row.kind;
            check(
                !self.rows.as_slice()[..i].iter().any(again),
                "two rows of one kind of counter on one object",
                at,
            )?;
        }
        Ok(())
    }

    /// A board checkpoint records a permanent's counter counts. The replay log is needed
    /// for counters on cards in other zones and for keyword counters' layer 6 timestamps.
    fn lingering(&self, s: &State<L>, _: &GameTable) -> Option<String> {
        self.rows.iter().find_map(|row| {
            if s.object(row.slot).zone != Zone::Battlefield {
                Some(format!(
                    "{} counters on a card off the battlefield",
                    row.kind.name()
                ))
            } else if row.timestamp != NO_TIMESTAMP {
                Some(format!("the timestamp of {} counters", row.kind.name()))
            } else {
                None
            }
        })
    }
}

impl<L: Layout> Relayout for CounterTable<L> {
    type In<M: Layout> = CounterTable<M>;

    fn relayout<M: Layout>(&self) -> CounterTable<M> {
        CounterTable {
            rows: queue(self.rows.as_slice(), |row| Row {
                slot: slot(row.slot),
                kind: row.kind,
                count: number(row.count),
                timestamp: row.timestamp,
            }),
        }
    }
}

/// The counters on one object, of every kind: to read a count and to list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountersOf<'a, L: Layout = Small> {
    fields: Counters<L>,
    rows: CounterRows<'a, L>,
}

/// The three counter kinds stored in fields on [`Counters`], in their [`CounterKind::ALL`]
/// order.
const FIELD_KINDS: &[CounterKind] = &[
    CounterKind::PlusOne,
    CounterKind::MinusOne,
    CounterKind::Loyalty,
];

const _: () = assert!(
    (CounterKind::PlusOne as u8) < (CounterKind::MinusOne as u8)
        && (CounterKind::MinusOne as u8) < (CounterKind::Loyalty as u8)
);

impl<L: Layout> CountersOf<'_, L> {
    /// How many counters of a kind are on the object
    /// (see [CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)).
    #[inline]
    pub fn get(&self, kind: CounterKind) -> L::Count {
        match self.fields.field(kind) {
            Some(n) => n,
            None => self.rows.get(kind),
        }
    }

    /// Whether the object has a counter of any kind, as "with a counter on it" asks.
    #[inline]
    pub fn any(&self) -> bool {
        self.iter().next().is_some()
    }

    /// How many counters of every kind are on the object together.
    pub fn total(&self) -> u64 {
        self.iter().map(|(_, n)| n.to_i64().unsigned_abs()).sum()
    }

    /// Each kind the object has a counter of, with its count, in the order of the
    /// vocabulary's list: the same for two objects with the same counters, however they came
    /// by them.
    pub fn iter(&self) -> impl Iterator<Item = (CounterKind, L::Count)> + '_ {
        let kinds = if self.rows.rows.is_empty() {
            if self.fields == Counters::NONE {
                &[][..]
            } else {
                FIELD_KINDS
            }
        } else {
            CounterKind::ALL
        };
        kinds.iter().filter_map(|&kind| {
            let n = self.get(kind);
            (n > L::Count::ZERO).then_some((kind, n))
        })
    }

    /// The counts as a value that outlives the object, for an effect that reads them after
    /// moving it.
    #[inline]
    pub fn held(&self) -> CountersHeld<L> {
        let mut held = CountersHeld {
            fields: self.fields,
            rows: [None; HELD],
        };
        for (to, row) in held.rows.iter_mut().zip(self.rows.iter()) {
            *to = Some((row.kind, row.count));
        }
        debug_assert!(
            self.rows.iter().count() <= HELD,
            "an object has more kinds of counter than its last known information holds"
        );
        held
    }
}

/// The counters one object has that it keeps in no field: its rows of the table. What
/// [`State::signature`] compares beside the object, which says the rest.
#[derive(Clone, Copy, Debug)]
pub struct CounterRows<'a, L: Layout = Small> {
    /// The table's rows, or none where no store has an entry about the object.
    rows: &'a [Row<L>],
    slot: L::Slot,
}

impl<L: Layout> CounterRows<'_, L> {
    /// The object's rows.
    #[inline]
    fn iter(&self) -> impl Iterator<Item = &Row<L>> + '_ {
        let slot = self.slot;
        self.rows.iter().filter(move |row| row.slot == slot)
    }

    /// How many counters of a kind kept in the table the object has.
    #[inline]
    fn get(&self, kind: CounterKind) -> L::Count {
        self.iter()
            .find(|row| row.kind == kind)
            .map_or(L::Count::ZERO, |row| row.count)
    }
}

/// Equal when the two objects have the same number of counters of every kind of the table.
/// Keyword counters must also apply at the same point among layer 6 effects.
impl<L: Layout> PartialEq for CounterRows<'_, L> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        // Nearly always: nothing is stored about either object.
        if self.rows.is_empty() && other.rows.is_empty() {
            return true;
        }
        self.iter().count() == other.iter().count()
            && self.iter().all(|row| {
                other.iter().any(|candidate| {
                    (candidate.kind, candidate.count, candidate.timestamp)
                        == (row.kind, row.count, row.timestamp)
                })
            })
    }
}

impl<L: Layout> Eq for CounterRows<'_, L> {}

/// A permanent's counters when it left (see [CR 608.2h]): "the effect uses the object's
/// last known information." A snapshot lists only nonzero counts, whether the permanent
/// kept them in fields or in the table. A third kind widens the game to `Large`.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownCounters<L: Layout = Small>(L::Queue<CountOf<L>, 2>);

impl Copy for KnownCounters<Small> {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CountOf<L: Layout>(CounterKind, L::Count);

impl<L: Layout> Default for CountOf<L> {
    fn default() -> Self {
        Self(CounterKind::ALL[0], L::Count::ZERO)
    }
}

/// Positions with only field counters keep their pinned hash. Include table counters
/// in the same order as [`CountersOf::iter`] when the object had any.
impl<L: Layout> std::hash::Hash for KnownCounters<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let mut fields = Counters::<L>::NONE;
        for &CountOf(kind, n) in self.0.iter() {
            if let Some(field) = fields.field_mut(kind) {
                *field = n;
            } else {
                (kind, n).hash(h);
            }
        }
        fields.hash(h);
    }
}

impl<L: Layout> KnownCounters<L> {
    pub(crate) fn capture(counters: CountersOf<'_, L>) -> Result<Self, Full> {
        let mut saved = Self::default();
        for (kind, n) in counters.iter() {
            saved.0.push(CountOf(kind, n))?;
        }
        Ok(saved)
    }

    /// Whether the permanent had a counter of any kind.
    pub fn any(&self) -> bool {
        !self.0.is_empty()
    }

    /// How many counters of this kind the permanent had.
    pub fn get(&self, kind: CounterKind) -> L::Count {
        self.0
            .iter()
            .find(|row| row.0 == kind)
            .map_or(L::Count::ZERO, |row| row.1)
    }

    /// How many counters of every kind the permanent had together.
    pub fn total(&self) -> u64 {
        self.0.iter().map(|row| row.1.to_i64().unsigned_abs()).sum()
    }

    pub(crate) fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "last known counters",
            self.0.len(),
            <M::Queue<CountOf<M>, 2> as Queue<_>>::CAPACITY,
        )?;
        for row in self.0.iter() {
            fits_number::<M::Count>("last known counters", row.1.to_i64())?;
        }
        Ok(())
    }

    pub(crate) fn relayout<M: Layout>(&self) -> KnownCounters<M> {
        KnownCounters(queue(self.0.as_slice(), |row| {
            CountOf(row.0, number(row.1))
        }))
    }
}

/// How many kinds of table counter an effect can remember during its resolution:
/// more than any object of the pool's cards has at once. A count per kind of the
/// vocabulary's list would be a quarter kilobyte in every resolution's registers.
const HELD: usize = 6;

/// How many counters of each kind an object had: its last known information
/// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h): "the effect uses the
/// object's last known information"), the kinds it keeps in fields and its rows of the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CountersHeld<L: Layout = Small> {
    fields: Counters<L>,
    rows: [Option<(CounterKind, L::Count)>; HELD],
}

impl<L: Layout> CountersHeld<L> {
    /// How many counters of a kind the object had.
    #[inline]
    pub fn get(&self, kind: CounterKind) -> L::Count {
        match self.fields.field(kind) {
            Some(n) => n,
            None => self
                .rows
                .iter()
                .flatten()
                .find(|&&(k, _)| k == kind)
                .map_or(L::Count::ZERO, |&(_, n)| n),
        }
    }

    /// How many counters of every kind the object had together.
    pub fn total(&self) -> u64 {
        CounterKind::ALL
            .iter()
            .map(|&kind| self.get(kind).to_i64().unsigned_abs())
            .sum()
    }
}

impl<L: Layout> State<L> {
    /// The keyword counters to apply in layer 6, each with the timestamp of its kind
    /// on its object (see CR 613.7c).
    pub fn keyword_counters(&self) -> impl Iterator<Item = (L::Slot, CounterKind, u16)> + '_ {
        self.counters
            .rows
            .iter()
            .filter(|row| row.timestamp != NO_TIMESTAMP)
            .map(|row| (row.slot, row.kind, row.timestamp))
    }

    /// The counters that change power and toughness and are kept in no field, each with its
    /// count: +1/+2 and -0/-1, but not +1/+1 or -1/-1
    /// (see [CR 122.1a](https://yawgatog.com/resources/magic-rules/#R1221a): "A +X/+Y
    /// counter on a creature ... adds X to that object's power and Y to that object's
    /// toughness.").
    #[inline]
    pub fn other_pt_counters(&self) -> impl Iterator<Item = (L::Slot, (i8, i8), L::Count)> + '_ {
        self.counters
            .rows
            .iter()
            .filter_map(|row| Some((row.slot, row.kind.pt_change()?, row.count)))
    }

    /// How many counters of a kind are on the object in `slot`
    /// (see [CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)). A kind the object
    /// keeps in a field is one read; any other, with nothing stored about the object, one
    /// bit test more.
    #[inline]
    pub fn counters_of(&self, slot: L::Slot, kind: CounterKind) -> L::Count {
        match self.object(slot).counters.field(kind) {
            Some(n) => n,
            None => self.counter_rows(slot).get(kind),
        }
    }

    /// Whether some permanent has both a +1/+1 counter and a -1/-1 counter on it, which the check
    /// for state-based actions removes in pairs
    /// (see [CR 704.5q](https://yawgatog.com/resources/magic-rules/#R7045q)). Both kinds are
    /// fields of the object, so this reads nothing else of each permanent.
    #[inline]
    pub fn any_counter_pair(&self) -> bool {
        self.battlefield.iter().any(|&slot| {
            let counters = &self.object(slot).counters;
            !counters.minus_one.is_zero() && !counters.plus_one.is_zero()
        })
    }

    /// The counters on the object in `slot`, of every kind.
    #[inline]
    pub fn counters(&self, slot: L::Slot) -> CountersOf<'_, L> {
        CountersOf {
            fields: self.object(slot).counters,
            rows: self.counter_rows(slot),
        }
    }

    /// The counters the object in `slot` keeps in no field. With nothing stored about the
    /// object, one bit test.
    #[inline]
    pub(crate) fn counter_rows(&self, slot: L::Slot) -> CounterRows<'_, L> {
        CounterRows {
            rows: if self.keyed.contains(slot) {
                self.counters.rows.as_slice()
            } else {
                &[]
            },
            slot,
        }
    }

    /// Puts counters of a kind on an object
    /// (see [CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226): "Some spells and
    /// abilities refer to counters being put on an object."). Use a fresh
    /// [`Current`] from [`State::current`]. `layered` says whether the
    /// layers read them, which is the rules' to say, with the card in hand: the layer
    /// results are stale if so. [`Full`] if the kind is the first of its kind on the object
    /// and the table has no room for the row, or if the new count overflows [`Layout::Count`].
    #[inline]
    pub fn add_counters(
        &mut self,
        object: Current<ObjectRef<L>>,
        kind: CounterKind,
        amount: L::Count,
        layered: bool,
    ) -> Result<Event<L>, Full> {
        self.add_counters_with_cause(object, kind, amount, layered, CounterAction::Plain)
    }

    /// Puts counters of a kind on an object as part of the keyword action `action`.
    #[cold]
    #[inline(never)]
    pub fn add_action_counters(
        &mut self,
        object: Current<ObjectRef<L>>,
        kind: CounterKind,
        amount: L::Count,
        layered: bool,
        action: CounterAction,
    ) -> Result<Event<L>, Full> {
        self.add_counters_with_cause(object, kind, amount, layered, action)
    }

    #[inline]
    fn add_counters_with_cause(
        &mut self,
        object: Current<ObjectRef<L>>,
        kind: CounterKind,
        amount: L::Count,
        layered: bool,
        action: CounterAction,
    ) -> Result<Event<L>, Full> {
        let object = object.reference();
        let n = self
            .counters_of(object.slot, kind)
            .checked_add(amount)
            .ok_or(Full::here())?;
        self.set_counters(object.slot, kind, n)?;
        if layered
            || self
                .layer_inputs
                .contains(crate::static_ability::Inputs::ANY_COUNTERS)
        {
            self.flags.derived_dirty = true;
        }
        Ok(Event::CountersAdded {
            object,
            kind,
            amount,
            action,
            by: None,
        })
    }

    /// Removes `amount` counters of a kind from an object that has that many. `layered` as
    /// for [`State::add_counters`].
    #[inline]
    #[must_use]
    pub fn remove_counters(
        &mut self,
        object: Current<ObjectRef<L>>,
        kind: CounterKind,
        amount: L::Count,
        layered: bool,
    ) -> Event<L> {
        let object = object.reference();
        let take = amount;
        match self.object_mut(object.slot).counters.field_mut(kind) {
            Some(n) => *n -= take,
            None => self.take_row(object.slot, kind, take),
        }
        if layered
            || self
                .layer_inputs
                .contains(crate::static_ability::Inputs::ANY_COUNTERS)
        {
            self.flags.derived_dirty = true;
        }
        Event::CountersRemoved {
            object,
            kind,
            amount,
        }
    }

    /// Has the object in `slot` hold exactly `n` counters of a kind, with no event: as a
    /// permanent that enters with counters does (see CR 122.6), and as the board door arranges
    /// one.
    #[inline]
    pub(crate) fn set_counters(
        &mut self,
        slot: L::Slot,
        kind: CounterKind,
        n: L::Count,
    ) -> Result<(), Full> {
        match self.object_mut(slot).counters.field_mut(kind) {
            Some(field) => {
                *field = n;
                Ok(())
            }
            None => self.set_row(slot, kind, n),
        }
    }

    /// [`State::set_counters`] of a kind kept in the table: out of line, since the kinds
    /// every game puts on its permanents are fields.
    #[inline(never)]
    fn set_row(&mut self, slot: L::Slot, kind: CounterKind, n: L::Count) -> Result<(), Full> {
        let rows = &mut self.counters.rows;
        let found = rows
            .iter()
            .position(|row| row.slot == slot && row.kind == kind);
        let added = match (found, n.is_zero()) {
            (None, true) => None,
            (None, false) => {
                let i = rows.len();
                rows.push(Row {
                    slot,
                    kind,
                    count: n,
                    timestamp: NO_TIMESTAMP,
                })?;
                self.keyed.insert(slot);
                Some(i)
            }
            (Some(i), true) => {
                self.end_row(i);
                None
            }
            (Some(i), false) => {
                let row = &mut rows.as_mut_slice()[i];
                let increased = n > row.count;
                row.count = n;
                increased.then_some(i)
            }
        };
        // See CR 613.7c: "If that object or player already has a counter of that kind on it,
        // each counter of that kind receives a new timestamp identical to that of the new counter."
        if let Some(i) = added
            && kind.is_keyword()
        {
            let timestamp = self.take_timestamp();
            self.counters.rows.as_mut_slice()[i].timestamp = timestamp;
        }
        Ok(())
    }

    /// Takes `amount` counters from the row of a kind the object in `slot` has that many
    /// of.
    #[inline(never)]
    fn take_row(&mut self, slot: L::Slot, kind: CounterKind, amount: L::Count) {
        let rows = &mut self.counters.rows;
        let i = rows
            .iter()
            .position(|row| row.slot == slot && row.kind == kind)
            .expect("counters to take");
        let row = &mut rows.as_mut_slice()[i];
        row.count -= amount;
        if row.count.is_zero() {
            self.end_row(i);
        }
    }

    /// Ends the row at `i`, whose last counter is gone.
    fn end_row(&mut self, i: usize) {
        self.counters.rows.remove(i);
        self.settle_ended(Ended {
            any: true,
            layer_input: false,
            copy: false,
        });
    }
}

impl<'a, L: Layout> Observation<'a, L> {
    /// The counters on the object in `slot`. Public wherever the object is: a counter is a
    /// marker on it for every player to see (CR 122.1).
    pub fn counters(&self, slot: L::Slot) -> CountersOf<'a, L> {
        self.shown().counters(slot)
    }
}

#[cfg(test)]
mod tests;
