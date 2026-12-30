//! Mana abilities whose cost removes as many counters from their source as their controller says
//! ([`counted_removal`]), as "{T}, Remove any number of storage counters from this land: Add {W}
//! for each storage counter removed this way." says. A payment removes as few as it needs, and
//! at priority the player says how many.
//!
//! Implements: none. Pays the mana abilities that `mana::pay` implements.

use vellum_card::{Ability, Amount, CostAction, CounterKind, Prompt, Purpose};
use vellum_kernel::UnsignedNumber as _;

use crate::casting::affordable_x_options;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::answer;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;
use crate::table::{counted_removal, least_removed};

use super::changes::MatchingChanges;
use super::sources::can_tap;

/// How many counters an activation of `a` of the permanent in `slot` may remove, each number an
/// activation of its own to the planner. Empty where it can remove none that makes mana.
pub(super) fn numbers<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    (a, kind): (&Ability, CounterKind),
) -> std::ops::RangeInclusive<u8> {
    let most = s.counters_of(slot, kind).to_u64();
    least_removed(a)..=u8::try_from(most).unwrap_or(u8::MAX)
}

/// Whether the source of `a` in `slot`, if `a` is such an ability, can pay the rest of its cost
/// for some mana now: it has the counters, and can be tapped if the cost says {T}. True of any
/// other ability.
pub(super) fn source_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    counted_removal(a).is_none_or(|_| {
        has_counters(s, slot, a)
            && (!a.cost().does(CostAction::Tap) || can_tap(s, t, player, slot, s.derived(slot)))
    })
}

/// Whether the permanent in `slot` has the fewest counters that `a` may remove, for a cost that leaves
/// the number to the player.
pub(super) fn has_counters<L: Layout>(s: &State<L>, slot: L::Slot, a: &Ability) -> bool {
    counted_removal(a)
        .is_none_or(|kind| s.counters_of(slot, kind).to_u64() >= least_removed(a).into())
}

/// Asks `player` how many of the counters of `kind` on the permanent in `slot` to remove, at
/// least `least`, with the question that X in any other cost asks ([`Purpose::X`]).
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    kind: CounterKind,
    least: u64,
) -> Result<L::Count, Full> {
    let has = s.counters_of(slot, kind).to_u64();
    let options = affordable_x_options::<L>(least, |x| Ok(x <= has))?;
    let d = Decision::options(player, DecisionKind::X, options, Prompt::new(Purpose::X));
    let choice = answer(s, sink, &d)?;
    let Some(Opt::Number(n)) = d.candidates.option(choice) else {
        unreachable!("a number among the numbers offered");
    };
    Ok(n)
}

/// `spare` and `fewer` ([`super::rich::RichActivation`]) of an activation of `a` that removes
/// `number` counters: nothing for an ability that removes no number its controller says, or where
/// an effect may replace its mana by how much of it there is.
pub(super) fn among_numbers<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    a: &Ability,
    changes: &MatchingChanges<L::Slot>,
    number: u8,
) -> (u64, bool) {
    let Some(kind) = counted_removal(a) else {
        return (0, false);
    };
    if changes.can_replace() {
        return (0, false);
    }
    let counting = a.product().iter();
    let each = counting.filter(|term| !matches!(term.amount, Amount::Fixed(_)));
    let spare = if number > least_removed(a) {
        each.count() as u64 * changes.multiplier.max(1)
    } else {
        0
    };
    let more = number < u8::MAX && s.counters_of(slot, kind).to_u64() > number.into();
    (spare, more)
}
