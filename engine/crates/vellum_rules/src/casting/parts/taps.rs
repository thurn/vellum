//! Whether permanents can be untapped, or left untapped beside the mana, to pay a cost.
//!
//! Implements: none. Reads tap and untap costs for the rules declared by the parent module.

use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::{Chosen, Cost, CostAction, Measure, Words};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{CounterKind, State};
use crate::table::GameTable;

use super::eligibility::candidates_through;

/// What a cost that untaps chosen permanents does to the ability's source by its own {T} or {Q}.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::casting) enum SourceStatus {
    Unchanged,
    /// {T} taps it, so it may be one of the tapped permanents chosen, since a player pays the
    /// parts of a cost in any order (see CR 601.2h).
    Tapped,
    /// {Q} untaps it, so it can't be untapped again for the other part (see [CR 701.26b]): "Only
    /// tapped permanents can be untapped."
    ///
    /// [CR 701.26b]: https://yawgatog.com/resources/magic-rules/#R70126b
    Untapped,
}

impl SourceStatus {
    pub(in crate::casting) fn of(cost: &Cost) -> Self {
        if cost.does(CostAction::Tap) {
            Self::Tapped
        } else if cost.untaps() {
            Self::Untapped
        } else {
            Self::Unchanged
        }
    }
}

/// Whether `player` can pay the part `chosen` that untaps permanents ([`CostPart::untap_n`]) with
/// permanents tapped by now (see [CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully." What the cost does to the ability's source `itself`
/// decides whether that is one of them ([`SourceStatus`]).
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn untap_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    chosen: &Chosen,
    words: Words,
    source: SourceStatus,
) -> bool {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the card table refuses a cost the engine cannot pay");
    };
    let mut able = candidates_through(s, t, player, itself, CostAction::Untap, chosen, words);
    // A stun counter on it is removed instead (see CR 122.1d), and it stays tapped.
    if source == SourceStatus::Untapped && s.counters_of(itself, CounterKind::Stun).is_zero() {
        able.remove(itself);
    }
    if source == SourceStatus::Tapped
        && s.permanent_at(itself).is_some()
        && s.controller(itself) == player
        && chosen.filter.matches(s, t, itself, player, &words)
        && (!crate::continuous::rule_change::permanent_cant_remove_counters(
            s,
            t,
            itself,
            CounterKind::Stun,
        ) || s.counters_of(itself, CounterKind::Stun).is_zero())
    {
        able.insert(itself);
    }
    s.each_token(able).count() >= u64::from(n)
}

/// Whether `slot` is tapped and can be untapped to pay an untap cost (see CR 118.3, see CR 122.1d).
pub(super) fn can_untap_to_pay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).is_tapped()
        && !crate::continuous::rule_change::cant_untap(s, t, slot)
        && (!crate::continuous::rule_change::permanent_cant_remove_counters(
            s,
            t,
            slot,
            CounterKind::Stun,
        ) || s.counters_of(slot, CounterKind::Stun).is_zero())
}

/// Whether `n` of `able`, the permanents a part may tap, can be left out of the mana payment
/// so that `pays` still covers it. `pays` is asked with the permanents that may not tap for
/// mana: `exclude` and the ones kept for the part, in the state it is handed.
///
/// [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana abilities must be
/// activated before costs are paid." A permanent tapped for mana is then a tapped one, and
/// see [CR 118.3]: "a permanent that's already tapped can't be tapped to pay a cost".
///
/// A stack of tokens is one slot for several objects. The tokens kept back from one are split off
/// it in a copy of the state, so the rest of the stack may still pay the mana.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn tap_beside_mana<L: Layout>(
    s: &State<L>,
    able: Bitboard<L::Slot>,
    n: u16,
    exclude: Bitboard<L::Slot>,
    pays: &Pays<'_, L>,
) -> Result<bool, Full> {
    if s.each_token(able).count() == u64::from(able.one_per_stack().count()) {
        return Ok(keep_back(able, n, exclude, &|kept| pays(s, kept)));
    }
    keep_back_stacked(s, able, u64::from(n), exclude, pays)
}

/// [`tap_beside_mana`] once one object of `slot` is kept back for the part, with `n` more to keep
/// of `others`. Where `slot` is a stack, that object is one token of it, and the rest of the stack
/// is among the others.
pub(in crate::casting) fn tap_beside_mana_with<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    mut others: Bitboard<L::Slot>,
    n: u16,
    mut exclude: Bitboard<L::Slot>,
    pays: &Pays<'_, L>,
) -> Result<bool, Full> {
    if s.multiplicity(slot) == 1 {
        exclude.insert(slot);
        return tap_beside_mana(s, others, n, exclude, pays);
    }
    let mut split = s.clone();
    exclude.insert(split.split_token_stack(&mut Sink::off(), slot, 1)?);
    others.insert(slot);
    tap_beside_mana(&split, others, n, exclude, pays)
}

/// Whether the mana can still be paid in a state, with these permanents not tapping for it.
pub(in crate::casting) type Pays<'a, L> =
    dyn Fn(&State<L>, Bitboard<<L as Layout>::Slot>) -> bool + 'a;

/// How many of the ways to share the kept tokens between one slot and the others
/// [`keep_back_stacked`] tries from each end. A payment takes few tokens, so the ways that matter
/// leave few of a stack free, or keep few of it.
const SHARES_FROM_EACH_END: u64 = 32;

/// [`keep_back`] where a slot of `able` may hold several tokens: every number of them to keep
/// from one slot, and the rest from the others.
#[cold]
#[inline(never)]
fn keep_back_stacked<L: Layout>(
    s: &State<L>,
    able: Bitboard<L::Slot>,
    n: u64,
    exclude: Bitboard<L::Slot>,
    pays: &Pays<'_, L>,
) -> Result<bool, Full> {
    let there = s.each_token(able).count();
    if there < n {
        return Ok(false);
    }
    if n == 0 {
        return Ok(pays(s, exclude));
    }
    // Keeping more back never helps a payment.
    if !pays(s, exclude) {
        return Ok(false);
    }
    let Some(slot) = able
        .one_per_stack()
        .fold(None, |first, slot| first.or(Some(slot)))
    else {
        return Ok(false);
    };
    let mut others = able;
    others.remove(slot);
    let held = s.multiplicity(slot);
    let least = n.saturating_sub(there - held);
    let most = n.min(held);
    let mut take = most;
    loop {
        let mut kept = exclude;
        let found = if take == 0 {
            keep_back_stacked(s, others, n, kept, pays)?
        } else if take == held {
            kept.insert(slot);
            keep_back_stacked(s, others, n - take, kept, pays)?
        } else {
            let mut split = s.clone();
            kept.insert(split.split_token_stack(&mut Sink::off(), slot, take)?);
            keep_back_stacked(&split, others, n - take, kept, pays)?
        };
        if found {
            return Ok(true);
        }
        if take == least {
            return Ok(false);
        }
        take -= 1;
        if most - take == SHARES_FROM_EACH_END && take - least > SHARES_FROM_EACH_END {
            take = least + SHARES_FROM_EACH_END - 1;
        }
    }
}

/// [`tap_beside_mana`]'s search: every way to keep `n` of `able` back, stopping at the first
/// that pays. Keeping more back never helps a payment, so a set that fails ends its branch.
fn keep_back<S: crate::ids::SlotId>(
    able: Bitboard<S>,
    n: u16,
    exclude: Bitboard<S>,
    pays: &impl Fn(Bitboard<S>) -> bool,
) -> bool {
    if able.one_per_stack().count() < u32::from(n) {
        return false;
    }
    if n == 0 {
        return pays(exclude);
    }
    let mut every = exclude;
    every |= able;
    if pays(every) {
        return true;
    }
    if able.one_per_stack().count() == u32::from(n) || !pays(exclude) {
        return false;
    }
    // The sets without a slot already tried: each set of `n` is asked once.
    let rest = std::cell::Cell::new(able);
    able.any(|slot| {
        let mut others = rest.get();
        others.remove(slot);
        rest.set(others);
        let mut kept = exclude;
        kept.insert(slot);
        keep_back(others, n - 1, kept, pays)
    })
}
