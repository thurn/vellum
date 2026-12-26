//! The kinds of counter a permanent enters with ([`Entry::counters`], [`Entry::additional`]).
//!
//! Implements: none. Keeps the counters that its parent module puts as a permanent arrives.

use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use super::Entry;
use vellum_card::Types;
use vellum_card::effect::MOST_ARRIVAL_COUNTERS;

use crate::fixed::Full;
use crate::layout::Layout;

use crate::state::{CounterKind, State};

/// The most kinds of counter besides [`Entry::counters`] a permanent enters with: with it, those
/// an effect gives, its own (loyalty), and one that another permanent's replacement gives.
pub(super) const ADDITIONAL: usize = MOST_ARRIVAL_COUNTERS + 1;

/// What a permanent must be, as it would exist on the battlefield, to be given each kind of counter
/// of the effect that puts it there: one of these types, for the kind at the same place in
/// [`Entry::counters`] and then [`Entry::additional`], or [`Types::NONE`] for whatever it is. An
/// effect gives [`MOST_ARRIVAL_COUNTERS`] kinds at most. Every entry carries one, so it is small.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CountersIf([Types; MOST_ARRIVAL_COUNTERS]);

impl CountersIf {
    /// The same types for every kind of counter ([`vellum_card::PutOnto`]'s `counters_if`).
    pub(crate) const fn all(types: Types) -> Self {
        CountersIf([types; MOST_ARRIVAL_COUNTERS])
    }

    /// For the counters of each kind `only` lists, the types beside it. A kind that is not listed
    /// is given whatever the permanent is ([`vellum_card::Bring::ReturnCountedByType`]). `entry`
    /// holds the counters of the effect and no other.
    pub(crate) fn each<L: Layout>(entry: &Entry<L>, only: &[(CounterKind, Types)]) -> Self {
        let mut asked = [Types::NONE; MOST_ARRIVAL_COUNTERS];
        let places = std::iter::once(entry.counters).chain(entry.additional);
        for (types, place) in asked.iter_mut().zip(places) {
            let limited = place.and_then(|(kind, _)| only.iter().find(|&&(of, _)| of == kind));
            if let Some(&(_, wanted)) = limited {
                *types = wanted;
            }
        }
        CountersIf(asked)
    }

    /// Whether a permanent of `types` is given the counters at `place`.
    fn gives(self, place: usize, types: Types) -> bool {
        let wanted = self.0.get(place).copied().unwrap_or(Types::NONE);
        wanted.is_empty() || types.intersects(wanted)
    }
}

impl<L: Layout> Entry<L> {
    /// This entry, which has no counters yet, with those of `from` that `asked` gives a permanent
    /// of `types`.
    pub(in crate::replacement) fn with_counters_of(
        mut self,
        from: &Self,
        asked: CountersIf,
        types: Types,
    ) -> Result<Self, Full> {
        let places = std::iter::once(from.counters).chain(from.additional);
        for (place, counters) in places.enumerate() {
            if let Some((kind, n)) = counters
                && asked.gives(place, types)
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
