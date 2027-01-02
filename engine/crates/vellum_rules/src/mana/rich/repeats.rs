//! How often one payment may activate a mana ability of one permanent that does not tap it.
//!
//! Implements: none. Counts the activations that `mana::rich` plans.

pub(in crate::mana) mod shared;

use vellum_card::CounterKind;
use vellum_kernel::UnsignedNumber;

use super::super::limits::uses_left;
use super::super::max_extras;
use super::super::remembered::Paying;
use super::super::toll::Toll;
use super::{Extra, RichActivation};
use crate::bitboard::Bitboard;
use crate::card::{Ability, Limit, ObjectAbility};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, is_unlimited};

/// Of a mana ability of the permanent in `slot` that takes life or energy or has no limit ([`is_unlimited`]), how many times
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
    slot: L::Slot,
    paying: Paying<L>,
    a: &Ability,
    limit: Limit,
) -> Option<u64> {
    let toll = Toll::of(s, t, slot, a);
    let times = match toll.life {
        0 => u64::MAX,
        life => paying.life_for_mana(s, t, player) / u64::from(life),
    };
    let times = match toll.energy {
        0 => times,
        energy => times.min(paying.energy_for_mana(s, t, player) / u64::from(energy)),
    };
    (times == 0 || (limit == Limit::None && is_unlimited(a))).then_some(times)
}

/// How often the counters on the permanent in `slot` pay for a mana ability of its that removes
/// `n` of `kind` and can be activated as `limit` says: at most as often as a limit it has leaves
/// this turn (see CR 602.5b).
pub(super) fn counter_repeats<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (ability, limit): (ObjectAbility, Limit),
    (kind, n): (CounterKind, u8),
) -> u64 {
    let times = s.counters_of(slot, kind).to_u64() / u64::from(n);
    if limit == Limit::None {
        times
    } else {
        times.min(uses_left(s, t, slot, ability, limit))
    }
}

/// Adds an extra of the one permanent in `slot` whose `activations` it may make `count` times:
/// a mana ability without {T} whose cost removes counters from the permanent
/// ([`counter_repeats`]), or one whose whole cost is mana, life or both, as often as its limit and the life
/// allow. `unlimited` says that it has no limit ([`is_unlimited`]). One with a limit is never merged
/// with another permanent's, whose counters differ.
pub(super) fn push_repeated<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    count: u8,
    unlimited: bool,
    activations: Vec<RichActivation<L::Mana>>,
    extras: &mut Vec<Extra<L>>,
) -> Result<(), Full> {
    // One of an ability that works without limit is as good as many: the same ability of another
    // permanent pays for nothing more.
    if unlimited
        && let Some(existing) = extras
            .iter_mut()
            .find(|e| e.unlimited && e.count == count && e.activations == activations)
    {
        existing.members.insert(slot);
        existing.least = existing.least.min(s.definition(slot).key());
        return Ok(());
    }
    if extras.len() >= max_extras::<L>() {
        return Err(Full::here());
    }
    let most = activations
        .iter()
        .map(RichActivation::total_mana)
        .max()
        .unwrap_or(0);
    // However much life there is, a plan chooses how often to activate an unlimited ability whose
    // cost is life alone: activating all of it up front would leave lands untapped.
    let bound = unlimited
        && !activations.is_empty()
        && activations
            .iter()
            .all(|a| a.price.is_zero() && a.toll.life != 0 && a.toll.energy == 0);
    extras.push(Extra {
        members: Bitboard::single(slot),
        count,
        most,
        free: std::cell::OnceCell::new(),
        outcomes: std::cell::OnceCell::new(),
        least: s.definition(slot).key(),
        activations,
        repeats: true,
        unlimited,
        bound,
        ordered: false,
    });
    Ok(())
}
