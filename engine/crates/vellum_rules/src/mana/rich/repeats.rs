//! How often one payment may activate a mana ability of one permanent that does not tap it.
//!
//! Implements: none. Counts the activations that `mana::rich` plans.

use vellum_card::CounterKind;
use vellum_kernel::UnsignedNumber;

use super::super::remembered::Paying;
use crate::card::{Ability, Limit};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, is_unlimited, mana_energy, mana_life};

/// Of a mana ability that takes life or energy or has no limit ([`is_unlimited`]), how many times
/// what `player` may pay for mana covers what it takes (see CR 119.4 and see CR 118.3), `u64::MAX`
/// where it takes none.
/// How often a payment has a use for one without a limit is bounded by its cost
/// (`super::unlimited`). `None` for any other ability, and for one with {T} or a limit whose life and
/// energy the player has, which is an extra as any other ability of its cost is. `limit` is how
/// often the ability can be activated ([`State::activation_limit`]).
#[cold]
#[inline(never)]
pub(super) fn life_or_unlimited<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    a: &Ability,
    limit: Limit,
) -> Option<u64> {
    let times = match mana_life(a) {
        0 => u64::MAX,
        life => paying.life_for_mana(s, t, player) / u64::from(life),
    };
    let times = match mana_energy(a) {
        0 => times,
        energy => times.min(paying.energy_for_mana(s, t, player) / u64::from(energy)),
    };
    (times == 0 || (limit == Limit::None && is_unlimited(a))).then_some(times)
}

/// How often the counters on the permanent in `slot` pay for a mana ability of its that removes
/// `n` of `kind` and can be activated as `limit` says: at most once where it has a limit (see
/// CR 602.5b).
pub(super) fn counter_repeats<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    limit: Limit,
    (kind, n): (CounterKind, u8),
) -> u64 {
    let times = s.counters_of(slot, kind).to_u64() / u64::from(n);
    if limit == Limit::None {
        times
    } else {
        times.min(1)
    }
}
