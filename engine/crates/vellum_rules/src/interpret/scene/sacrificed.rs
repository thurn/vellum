//! What a resolution keeps of the permanents it sacrificed ([`vellum_card::Objects::Sacrificed`]).
//!
//! Implements: none. Reads for later instructions what `scene.rs` keeps under CR 608.2h.

use vellum_card::{Amount, CounterKind, Types};
use vellum_kernel::Number as _;

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;

/// What the last instruction to sacrifice anything sacrificed ([`vellum_card::Objects::Sacrificed`]): the
/// objects it became, and the totals of its numbers as it last was on the battlefield (see
/// CR 608.2h).
#[derive(Clone, Debug)]
pub(crate) struct Sacrificed<L: Layout> {
    pub(crate) objects: Bitboard<L::Slot>,
    /// The permanents sacrificed, counting each merged permanent once.
    pub(crate) count: u64,
    power: i64,
    toughness: i64,
    mana_value: i64,
    /// Every card type one or more of them had.
    types: Types,
    /// How many counters of each kind were on them, a row for each permanent and kind.
    counters: Vec<(CounterKind, i64)>,
}

impl<L: Layout> Scene<'_, L> {
    /// The permanents in `slots`, about to be sacrificed, as [`vellum_card::Objects::Sacrificed`] reads them
    /// afterward (see CR 608.2h).
    pub(crate) fn sacrificing(&self, slots: Bitboard<L::Slot>) -> Sacrificed<L> {
        let copies = |slot| i64::try_from(self.s.multiplicity(slot)).unwrap_or(i64::MAX);
        let total = |of: &dyn Fn(L::Slot) -> i64| {
            slots.fold(0i64, |sum, slot| {
                sum.saturating_add(of(slot).saturating_mul(copies(slot)))
            })
        };
        Sacrificed {
            objects: slots,
            count: self.s.count_objects(slots),
            power: total(&|slot| self.s.power(self.t, slot).to_i64()),
            toughness: total(&|slot| self.s.toughness(self.t, slot).to_i64()),
            mana_value: total(&|slot| {
                i64::try_from(self.s.mana_value(self.t, slot)).unwrap_or(i64::MAX)
            }),
            types: slots.fold(Types::NONE, |all, slot| {
                all.union(self.s.types(self.t, slot))
            }),
            counters: slots.fold(Vec::new(), |mut all, slot| {
                let held = self.s.counters(slot);
                all.extend(
                    held.iter()
                        .map(|(kind, n)| (kind, n.to_i64().saturating_mul(copies(slot)))),
                );
                all
            }),
        }
    }

    /// What the last instruction to sacrifice anything sacrificed, where it is now.
    pub(super) fn sacrificed_objects(&self) -> Bitboard<L::Slot> {
        (self.registers.sacrificed.as_ref()).map_or(Bitboard::EMPTY, |kept| kept.objects)
    }

    /// The card types that what the last instruction to sacrifice anything sacrificed had before
    /// the sacrifice (see CR 608.2h), or none when nothing was sacrificed.
    pub(in crate::interpret) fn sacrificed_types(&self) -> Types {
        (self.registers.sacrificed.as_ref()).map_or(Types::NONE, |kept| kept.types)
    }

    /// `amount`, a number of [`vellum_card::Objects::Sacrificed`], as it was before the sacrifice (see
    /// CR 608.2h), or zero when nothing was sacrificed.
    #[cold]
    #[inline(never)]
    pub(super) fn sacrificed_number(&self, amount: Amount) -> i64 {
        let Some(kept) = self.registers.sacrificed.as_ref() else {
            return 0;
        };
        if let Amount::Power(_) = amount {
            return kept.power;
        }
        if let Amount::Toughness(_) = amount {
            return kept.toughness;
        }
        if let Amount::ManaValue(_) = amount {
            return kept.mana_value;
        }
        // The counters of one kind, or else of every kind.
        let of = if let Amount::Counters(_, kind) = amount {
            Some(kind)
        } else {
            debug_assert!(matches!(amount, Amount::AllCounters(_)));
            None
        };
        (kept.counters.iter())
            .filter(|&&(kind, _)| of.is_none_or(|of| of == kind))
            .fold(0i64, |sum, &(_, n)| sum.saturating_add(n))
    }
}
