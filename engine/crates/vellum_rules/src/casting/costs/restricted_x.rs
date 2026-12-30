//! "Spend only black mana on X." of a spell, and which symbols of a cost with it life may pay for.
//! "Spend only mana of the chosen color to activate this ability."
//!
//! Implements: none. The parent module's rules.

use vellum_card::mana::{Hybrid, HybridCounts as _, SymbolCount};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{activations, total_by_symbol};
use crate::card::{Ability, Cost, Face, ManaColor, ManaCost};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Casting, StackEntry, State};
use crate::table::{Capability, GameTable};

/// Makes the mana for the announced `x` of a spell cast as `face` symbols of the one kind of mana that
/// may pay for it ([`vellum_card::CostPart::SpendOnlyOnX`]), or hybrid symbols of the two kinds
/// ([`vellum_card::CostPart::SpendOnlyOnXColors`]). `cost` is what is still to pay. A
/// reduction of generic mana comes off the other generic mana before X, as `XMage` and Forge both play
/// it: no rule says which it is. So X needs that kind of mana for as much of it as generic mana is left.
#[cold]
#[inline(never)]
pub(super) fn reserve<L: Layout>(
    face: &Face,
    x: u64,
    cost: &mut PaymentCost<L>,
) -> Result<(), Full> {
    let printed = Cost::of(face.cost, face.additional_cost);
    activations::restrict_x(cost, &printed, x, 0)
}

/// Makes the generic mana still to pay for `ability` of the permanent in `slot` symbols of the color
/// chosen for that permanent, if only mana of that color may pay for it
/// ([`Ability::spends_only_mana_of_chosen_color`]). The cost itself is still generic mana, so this
/// comes after its increases and reductions. With no color chosen the generic mana stays as it is,
/// and [`lacks_chosen_color`] refuses the activation.
#[cold]
#[inline(never)]
pub(super) fn ask_for_chosen_color<L: Layout, N: SymbolCount>(
    s: &State<L>,
    slot: L::Slot,
    ability: &Ability,
    cost: &mut ManaCost<N, N>,
) -> Result<(), Full> {
    if !ability.spends_only_mana_of_chosen_color() {
        return Ok(());
    }
    let Some(color) = crate::mana::chosen_color(s, slot) else {
        return Ok(());
    };
    let generic: u64 = cost.generic.into();
    let symbols = &mut cost.symbols[color.index()];
    let total = (*symbols).into().checked_add(generic);
    *symbols = (total.and_then(|total| N::try_from(total).ok())).ok_or_else(Full::here)?;
    cost.generic = N::NO_SYMBOLS;
    Ok(())
}

/// Whether `ability` of the permanent in `slot` still costs mana that only mana of a chosen color may
/// pay, and no color was chosen for the permanent: one that became a copy of a permanent with such
/// an ability after it entered. No mana is of that color, so nothing pays the cost.
#[inline]
pub(in crate::casting) fn lacks_chosen_color<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
    cost: ManaCost,
) -> bool {
    t.can(Capability::SpendOnlyOnX)
        && ability.spends_only_mana_of_chosen_color()
        && !cost.is_zero()
        && crate::mana::chosen_color(s, slot).is_none()
}

/// How many symbols of `color` in the total cost of `entry` stand for an {X} that only that mana may
/// pay for ([`activations::restrict_x`]). Such an {X} is still generic mana (see CR 107.4b), so "For
/// each {B} in a cost, you may pay 2 life rather than pay that mana." is not about it. None, after one
/// test, in a game with no such cost.
#[inline]
pub(in crate::casting) fn symbols_of_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    color: ManaColor,
) -> Result<u8, Full> {
    if t.can(Capability::SpendOnlyOnX) {
        reserved(s, t, entry, c, color)
    } else {
        Ok(0)
    }
}

/// [`symbols_of_x`] in a game with such a cost: what the cost has more of than with an X of 0.
#[cold]
#[inline(never)]
fn reserved<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    color: ManaColor,
) -> Result<u8, Full> {
    // Every symbol of an ability's cost that only mana of a chosen color pays is generic mana
    // ([`ask_for_chosen_color`]).
    if (entry.ability_in(t)).is_some_and(Ability::spends_only_mana_of_chosen_color) {
        let all = total_by_symbol(s, t, entry, c, 0)?.symbols_of(color);
        return Ok(u8::try_from(all).unwrap_or(u8::MAX));
    }
    // What convoke has paid is taken from both totals, and the smaller may not have so many symbols.
    let mut unpaid = *c;
    unpaid.paid_colors = 0;
    let mut without_x = entry.clone();
    without_x.x = L::Count::ZERO;
    let all = total_by_symbol(s, t, entry, &unpaid, 0)?.symbols_of(color);
    let own = total_by_symbol(s, t, &without_x, &unpaid, 0)?.symbols_of(color);
    Ok(u8::try_from(all.saturating_sub(own)).unwrap_or(u8::MAX))
}

/// The color whose mana spent on X the spell `entry` counts
/// ([`vellum_card::PaidAmount::ColorSpentOnX`]) and the place of the hybrid symbols of its {X}
/// among those of a cost ([`Hybrid::PAIRS`]). The caller asks only in a game with
/// [`Capability::SpendOnlyOnX`] and [`Capability::ManaSpent`].
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
fn counted<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<(ManaColor, usize)> {
    entry.spell()?;
    let face = t.def(entry.card()).face(entry.face());
    let pair = Hybrid::pair(face.x_colors()?.0)?;
    Some((face.color_counted_on_x()?, pair))
}

/// The costs that `cost`, still to pay for the spell `entry`, can be paid as, the most mana of the
/// color that the spell counts on X first: "You gain life equal to the damage dealt, but not more
/// than the amount of {B} spent on X" (see CR 601.2h: the player chooses which mana pays). The last
/// is `cost` itself, which leaves each symbol to either color.
pub(in crate::casting) fn most_counted_first<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    cost: PaymentCost<L>,
) -> Vec<PaymentCost<L>> {
    let Some((color, pair)) = counted(t, entry) else {
        return vec![cost];
    };
    let either = cost.hybrid.count(pair);
    let counting = |n: u64| {
        let mut way = cost;
        let symbols = &mut way.symbols[color.index()];
        let total: u64 = (*symbols).into();
        *symbols = total.checked_add(n)?.try_into().ok()?;
        way.hybrid = cost.hybrid.try_with_count(pair, either - n)?;
        Some(way)
    };
    let mut ways: Vec<_> = (1..=either).rev().filter_map(counting).collect();
    ways.push(cost);
    ways
}

/// Keeps for the spell on top of the stack how much of the mana spent on it so far was spent on its
/// {X}, of the color it counts ([`State::number_for_spell`]): what is left of that color once the
/// symbols of the color are paid, and no more than X asks for. What each kind of mana was spent as
/// is recorded first ([`State::color_spent`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn note_counted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(), Full> {
    let Some(entry) = s.stack().last() else {
        return Ok(());
    };
    let (Some((color, pair)), Some(spell)) = (counted(t, entry), entry.spell()) else {
        return Ok(());
    };
    let cost = total_by_symbol(s, t, entry, c, 0)?;
    let own: u64 = cost.symbols[color.index()].into();
    let spent = u64::from(s.color_spent(spell.slot, color));
    let on_x = spent.saturating_sub(own).min(cost.hybrid.count(pair));
    let more = on_x.saturating_sub(s.number_for_spell(spell.slot).to_u64());
    let more = L::Count::try_from_u64(more).ok_or_else(Full::here)?;
    s.add_number_for_spell(spell.slot, more)
}

/// Whether the spell `entry` counts the mana of a color spent on its {X}.
#[inline]
pub(in crate::casting) fn counts<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::SpendOnlyOnX) && t.can(Capability::ManaSpent) && counted(t, entry).is_some()
}
