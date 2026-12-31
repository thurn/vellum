//! Last-known numbers on a permanent, stored together so games need no extra space.
//!
//! Implements: none. Stores snapshots requested by the rules.

use vellum_card::{CounterKind, Filter, Objects, Subtype, Zone};

use crate::counters::{Counters, CountersOf};
use crate::fit::{Misfit, fits_number, room};
use crate::fixed::Full;
use crate::layout::{Layout, Number, Queue, Small};
use crate::relayout::{number, queue};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// A permanent's counters and attachment counts when it left (see [CR 608.2h]): "the effect uses the object's
/// last known information." A snapshot lists only nonzero counts, whether the permanent
/// kept them in fields or in the table. A third kind widens the game to `Large`.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownCounts<L: Layout = Small>(L::Queue<CountOf<L>, 2>);

impl Copy for KnownCounts<Small> {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CountOf<L: Layout>(Kind, L::Count);

/// The nonzero counts share space in the snapshot. An attachment is never a counter.
/// The three attachment counts are written as kinds that only a player has (see CR 122.1), because the
/// kinds of counter fill nearly every value of their byte and a tag of its own would widen each row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Kind(CounterKind);

impl Kind {
    const AURA: Kind = Kind(CounterKind::Poison);
    const EQUIPMENT: Kind = Kind(CounterKind::Energy);
    const BOTH: Kind = Kind(CounterKind::Experience);

    /// The kind of counter, or `None` for a count of attachments.
    fn counter(self) -> Option<CounterKind> {
        (![Self::AURA, Self::EQUIPMENT, Self::BOTH].contains(&self)).then_some(self.0)
    }
}

/// A counter is hashed as 0 and its kind, and the attachment counts as 1, 2 and 3, so a pinned
/// position hash doesn't depend on which kinds stand for them.
impl std::hash::Hash for Kind {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match *self {
            Self::AURA => h.write_isize(1),
            Self::EQUIPMENT => h.write_isize(2),
            Self::BOTH => h.write_isize(3),
            Self(kind) => {
                h.write_isize(0);
                kind.hash(h);
            }
        }
    }
}

impl<L: Layout> Default for CountOf<L> {
    fn default() -> Self {
        Self(Kind(CounterKind::ALL[0]), L::Count::ZERO)
    }
}

/// Positions with only field counters keep their pinned hash. Include table counters
/// in the same order as [`CountersOf::iter`] when the object had any.
impl<L: Layout> std::hash::Hash for KnownCounts<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let mut fields = Counters::<L>::NONE;
        for &CountOf(kind, n) in self.0.iter() {
            let Some(kind) = kind.counter() else {
                (kind, n).hash(h);
                continue;
            };
            if let Some(field) = fields.field_mut(kind) {
                *field = n;
            } else {
                (kind, n).hash(h);
            }
        }
        fields.hash(h);
    }
}

impl<L: Layout> KnownCounts<L> {
    pub(crate) fn capture(counters: CountersOf<'_, L>) -> Result<Self, Full> {
        let mut saved = Self::default();
        for (kind, n) in counters.iter() {
            let kind = Kind(kind);
            debug_assert!(kind.counter().is_some(), "only a player has {kind:?}");
            saved.0.push(CountOf(kind, n))?;
        }
        Ok(saved)
    }

    /// Whether the permanent had a counter of any kind.
    pub fn any(&self) -> bool {
        self.0.iter().any(|row| row.0.counter().is_some())
    }

    /// How many counters of this kind the permanent had.
    pub fn get(&self, kind: CounterKind) -> L::Count {
        self.0
            .iter()
            .find(|row| row.0.counter() == Some(kind))
            .map_or(L::Count::ZERO, |row| row.1)
    }

    /// How many counters of every kind the permanent had together.
    pub fn total(&self) -> u64 {
        self.0
            .iter()
            .filter(|row| row.0.counter().is_some())
            .map(|row| row.1.to_i64().unsigned_abs())
            .sum()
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

    pub(crate) fn relayout<M: Layout>(&self) -> KnownCounts<M> {
        KnownCounts(queue(self.0.as_slice(), |row| {
            CountOf(row.0, number(row.1))
        }))
    }
}

/// What a count of permanents attached to the source asks for.
#[derive(Clone, Copy)]
pub enum Attachments {
    Auras,
    Equipment,
    Either,
}

impl Attachments {
    /// Recognizes the same count on a living or departed source.
    pub fn of_source(objects: &Objects) -> Option<Self> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        } = objects
        else {
            return None;
        };
        let ([Filter::AttachedTo(Objects::This), kind] | [kind, Filter::AttachedTo(Objects::This)]) =
            *parts
        else {
            return None;
        };
        let aura = Filter::Subtype(Subtype::Aura);
        let equipment = Filter::Subtype(Subtype::Equipment);
        if *kind == aura {
            Some(Self::Auras)
        } else if *kind == equipment {
            Some(Self::Equipment)
        } else if let Filter::AnyOf(pair) = kind
            && (pair == &[aura, equipment] || pair == &[equipment, aura])
        {
            Some(Self::Either)
        } else {
            None
        }
    }

    /// An object with both subtypes counts once (see CR 608.2h).
    pub fn count<L: Layout>(self, counts: &KnownCounts<L>) -> i64 {
        counts
            .0
            .iter()
            .filter(|row| match row.0 {
                Kind::AURA => !matches!(self, Self::Equipment),
                Kind::EQUIPMENT => !matches!(self, Self::Auras),
                Kind::BOTH => true,
                Kind(_) => false,
            })
            .map(|row| row.1.to_i64())
            .sum()
    }
}

impl<L: Layout> State<L> {
    /// Save the counts before anything in the batch leaves, including Auras that will
    /// soon be put into a graveyard (see CR 608.2h): "the effect uses the object's last
    /// known information."
    #[cold]
    #[inline(never)]
    pub fn keep_attachment_counts(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        let mut counts = [0_i64; 3];
        for &slot in self.battlefield() {
            if self.object(slot).attached_to() != Some(source.slot) {
                continue;
            }
            let kind = match (
                self.has_subtype(t, slot, Subtype::Aura),
                self.has_subtype(t, slot, Subtype::Equipment),
            ) {
                (true, false) => 0,
                (false, true) => 1,
                (true, true) => 2,
                (false, false) => continue,
            };
            counts[kind] += 1;
        }
        if let Some(row) = self
            .last_known
            .as_mut_slice()
            .iter_mut()
            .find(|row| row.object() == source)
        {
            for (kind, n) in [Kind::AURA, Kind::EQUIPMENT, Kind::BOTH]
                .into_iter()
                .zip(counts)
            {
                if n != 0 {
                    row.counters.0.push(CountOf(
                        kind,
                        L::Count::try_from_i64(n).ok_or_else(Full::here)?,
                    ))?;
                }
            }
        }
        Ok(())
    }
}
