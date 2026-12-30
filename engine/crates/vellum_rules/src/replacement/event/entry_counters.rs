//! The kinds of counter a permanent enters with ([`Entry::counters`], [`Entry::additional`]).
//!
//! Implements: none. Keeps the counters that its parent module puts as a permanent arrives.

use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use super::Entry;
use vellum_card::effect::MOST_ARRIVAL_COUNTERS;
use vellum_card::{Filter, Subtype, Types, Words};

use crate::fixed::Full;
use crate::layout::Layout;

use crate::state::{CounterKind, Derived, State};
use crate::table::GameTable;

/// The most kinds of counter besides [`Entry::counters`] a permanent enters with: with it, those
/// an effect gives, its own (loyalty), and one that another permanent's replacement gives.
pub(super) const ADDITIONAL: usize = MOST_ARRIVAL_COUNTERS + 1;

/// What a permanent must be, as it would exist on the battlefield, to be given each kind of counter
/// of the effect that puts it there, for the kind at the same place in [`Entry::counters`] and then
/// [`Entry::additional`]. An effect gives [`MOST_ARRIVAL_COUNTERS`] kinds at most. Every entry carries one, so it is small.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CountersIf([Wanted; MOST_ARRIVAL_COUNTERS]);

/// What a permanent must be to be given one kind of counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Wanted {
    Anything,
    /// A permanent of one of these types.
    Types(Types),
    Subtype(Subtype),
    /// A permanent whose mana cost contains {X}.
    CostHasX,
}

impl Wanted {
    /// What `filter` accepts, on an object with `words`. The card table admits these alone
    /// ([`vellum_card::Bring::ReturnCountedByFilter`]).
    pub(crate) fn by(filter: &Filter, words: &Words) -> Self {
        if let Filter::Types(types) = *filter {
            Wanted::Types(types)
        } else if let Filter::SubtypeWord(word) = *filter {
            Wanted::Subtype(word.read(words))
        } else if let Filter::ManaCostHasX = *filter {
            Wanted::CostHasX
        } else {
            unreachable!("the card table admits types, a subtype or {{X}} in the cost")
        }
    }
}

impl CountersIf {
    /// The same types for every kind of counter ([`vellum_card::PutOnto`]'s `counters_if`).
    pub(crate) const fn all(types: Types) -> Self {
        CountersIf([Wanted::Types(types); MOST_ARRIVAL_COUNTERS])
    }

    /// For the counters of each kind, what `wanted` says of it
    /// ([`vellum_card::Bring::ReturnCountedByType`],
    /// [`vellum_card::Bring::ReturnCountedByFilter`]). `entry` holds the counters of the effect and
    /// no other.
    pub(crate) fn each<L: Layout>(
        entry: &Entry<L>,
        wanted: &dyn Fn(CounterKind) -> Wanted,
    ) -> Self {
        let mut asked = [Wanted::Anything; MOST_ARRIVAL_COUNTERS];
        let places = std::iter::once(entry.counters).chain(entry.additional);
        for (asked, place) in asked.iter_mut().zip(places) {
            if let Some((kind, _)) = place {
                *asked = wanted(kind);
            }
        }
        CountersIf(asked)
    }

    /// Whether a permanent with the characteristics `of`, and {X} in its mana cost if
    /// `cost_has_x`, is given the counters at `place`.
    fn gives<L: Layout>(
        self,
        t: &GameTable,
        place: usize,
        of: &Derived<L>,
        cost_has_x: bool,
    ) -> bool {
        match self.0.get(place) {
            None | Some(Wanted::Anything) => true,
            Some(&Wanted::Types(types)) => of.types.intersects(types),
            Some(&Wanted::Subtype(subtype)) => of.subtypes.contains(t.subtypes(), subtype),
            Some(Wanted::CostHasX) => cost_has_x,
        }
    }
}

impl<L: Layout> Entry<L> {
    /// This entry, which has no counters yet, with those of `from` that `asked` gives a permanent
    /// with the characteristics `of`, and {X} in its mana cost if `cost_has_x`.
    pub(in crate::replacement) fn with_counters_of(
        mut self,
        t: &GameTable,
        from: &Self,
        asked: CountersIf,
        of: &Derived<L>,
        cost_has_x: bool,
    ) -> Result<Self, Full> {
        let places = std::iter::once(from.counters).chain(from.additional);
        for (place, counters) in places.enumerate() {
            if let Some((kind, n)) = counters
                && asked.gives(t, place, of, cost_has_x)
            {
                self.enters_with(kind, n)?;
            }
        }
        Ok(self)
    }

    /// Adds `n` counters of `kind` to what the permanent enters with, to those of the same kind
    /// if there are any. [`Full`] for more kinds than there are places.
    pub(crate) fn enters_with(&mut self, kind: CounterKind, n: L::Count) -> Result<(), Full> {
        for place in std::iter::once(&mut self.counters).chain(&mut self.additional) {
            match place {
                Some((k, have)) if *k == kind => {
                    *have = have.checked_add(n).ok_or_else(Full::here)?;
                    return Ok(());
                }
                None => {
                    *place = Some((kind, n));
                    return Ok(());
                }
                Some(_) => {}
            }
        }
        Err(Full::here())
    }

    /// Takes `fewer` loyalty counters from those the permanent enters with, and none below zero:
    /// compleated's "that many loyalty counters minus two for each of those mana symbols" (see
    /// CR 702.150a). One left with none is put into its owner's graveyard by the state-based
    /// actions (see CR 704.5i).
    #[cold]
    pub(crate) fn fewer_loyalty(&mut self, fewer: u8) {
        for place in std::iter::once(&mut self.counters).chain(&mut self.additional) {
            if let Some((CounterKind::Loyalty, n)) = place {
                *n = n.saturating_sub(L::Count::from(fewer));
            }
        }
    }
}

/// Puts the counters of [`Entry::additional`] on a permanent that just arrived.
#[cold]
#[inline(never)]
pub(super) fn additional<L: Layout>(
    s: &mut State<L>,
    permanent: Permanent<L>,
    additional: [Option<(CounterKind, L::Count)>; ADDITIONAL],
) -> Result<(), Full> {
    for (kind, amount) in additional.into_iter().flatten() {
        let object = s
            .current(crate::state::ObjectRef::from(permanent))
            .expect("just arrived");
        let _ = s.add_counters(object, kind, amount, false)?;
    }
    Ok(())
}
