//! "Spend only black mana on X." of a spell, and which symbols of a cost with it life may pay for.
//! "Spend only mana of the chosen color to activate this ability."
//!
//! Implements: none. The parent module's rules.

use vellum_card::mana::{Hybrid, HybridCounts as _, SymbolCount};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{activations, total_by_symbol};
use crate::card::{Ability, Castings, Cost, Face, ManaColor, ManaCost};
use crate::casting::any_mana::Spends;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Casting, ObjectRef, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};

/// Makes the mana for the unpaid part of the announced X of the spell `entry`, cast as `face`,
/// symbols of the one kind of mana that may pay for it ([`vellum_card::CostPart::SpendOnlyOnX`]),
/// or hybrid symbols of the two kinds ([`vellum_card::CostPart::SpendOnlyOnXColors`]). `cost` is
/// what is still to pay. A reduction of generic mana comes off the other generic mana before X, as
/// `XMage` and Forge both play it: no rule says which it is. Objects tapped or exiled for generic
/// mana (`c.substituted`) pay X first, since they do not spend mana (see CR 107.4b, see CR 702.51a).
#[cold]
#[inline(never)]
pub(super) fn reserve<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    (face, costs): (&Face, Castings),
    mut cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    if face.x_mana().is_some() || face.x_colors().is_some() {
        let printed = Cost::of(face.cost, face.additional_cost);
        activations::restrict_x(
            &mut cost,
            &printed,
            entry.x.to_u64(),
            u64::from(c.substituted),
        )?;
    }
    if face.spends_one_of_each_color_on_x(costs) {
        return one_of_each_color(s, t, entry, c, cost);
    }
    Ok(cost)
}

/// `cost`, by the symbols of `entry`, with the unpaid part of its restricted {X} reserved as
/// colored or hybrid symbols ([`reserve`]).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
fn with_reserved_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        return Ok(cost);
    };
    let face = t.def(card).face(face);
    reserve(s, t, entry, c, (face, costs), cost)
}

/// The most that X can be where no more than one mana of each color may be spent on it.
pub(super) const COLORS: u8 = 5;

/// `cost`, still to pay for the spell `entry` with a kicker {X} that takes at most one mana of each
/// color ([`vellum_card::CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X`]), with a symbol of its own color for each
/// mana of X. The player says as they pay which colors those are (see CR 601.2h), so this finds them anew
/// each time from what the player has: the colors that creatures were tapped for, then those of mana
/// they have made already, and of such sets the first that they can pay. As in [`reserve`], what
/// reduces generic mana comes off the other generic mana first.
#[cold]
#[inline(never)]
fn one_of_each_color<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    let needed = entry
        .x
        .to_u64()
        .saturating_sub(u64::from(c.substituted))
        .min(cost.generic.to_u64());
    let Some(object) = entry.object().filter(|_| needed > 0) else {
        return Ok(cost);
    };
    let colors = u8::try_from(needed).unwrap_or(COLORS).min(COLORS);
    let floating = s.player(c.player).mana().amounts();
    let rank = |of: &u8| {
        let has = |color: &usize| of & (1 << color) != 0;
        let tapped = (0..5).filter(has).filter(|&color| c.paid(color) > 0);
        let made = (0..5)
            .filter(has)
            .filter(|&color| !floating[color].is_zero());
        std::cmp::Reverse((tapped.count(), made.count()))
    };
    let mut sets: Vec<u8> = (0..1u8 << COLORS)
        .filter(|set| set.count_ones() == colors.into())
        .collect();
    vellum_kernel::sorting::by_key(&mut sets, rank);
    let with = |set: u8| {
        let mut way = cost;
        way.generic -= L::Mana::from(colors);
        for (color, symbols) in way.symbols.iter_mut().take(5).enumerate() {
            if set & (1 << color) != 0 {
                *symbols = symbols.checked_add(L::Mana::ONE).ok_or_else(Full::here)?;
            }
        }
        Ok(way)
    };
    let (exclude, paying) = (
        super::spent_by_entry(s, t, entry),
        crate::mana::Paying::entry(s, t, entry, false),
    );
    for &set in &sets {
        let way = with(set)?;
        let as_paid = super::with_any_mana(s, t, c, object, way)?;
        if crate::mana::payable(s, t, c.player, as_paid, exclude, paying)? {
            return Ok(way);
        }
    }
    with(sets[0])
}

/// Whether the kicker {X} of the spell `entry` takes at most one mana of each color.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
pub(in crate::casting) fn takes_one_of_each_color<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> bool {
    t.can(Capability::SpendOnlyOnX)
        && matches!(entry.item, StackItem::Spell { card, face, costs, .. }
            if t.def(card).face(face).spends_one_of_each_color_on_x(costs))
}

/// The costs that `remaining`, still to pay by hand for `entry`, can be paid as, any of which will do,
/// where there may be several: `None` for almost every cost. Mana of a color may be spent as mana of
/// others (`color_as`, [`vellum_card::ManaCost::ways_with_color_as`]), and a kicker {X} may take one mana of
/// each of any colors ([`one_of_each_color`]). Mana already spent of such a color was spent on X as far
/// as X asks for it, since the player says what each mana pays for only as the whole cost is paid.
#[inline]
pub(in crate::casting) fn ways_by_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    remaining: PaymentCost<L>,
    color_as: Option<(ManaColor, vellum_card::Colors)>,
) -> Result<Option<Vec<PaymentCost<L>>>, Full> {
    let mut ways = vec![];
    if takes_one_of_each_color(t, entry) {
        ways = sets_by_hand(s, t, entry, c, remaining)?;
    } else if color_as.is_none() {
        return Ok(None);
    }
    // What is left as the payment so far has it.
    if !ways.contains(&remaining) {
        ways.push(remaining);
    }
    Ok(Some(match color_as {
        Some((from, to)) => (ways.into_iter())
            .flat_map(|way| way.ways_with_color_as(from, to))
            .collect(),
        None => ways,
    }))
}

/// The [`ways_by_hand`] of a kicker {X}: for each set of as many colors as X takes, a symbol for each
/// that no mana was spent of yet, and generic mana for the rest.
#[cold]
#[inline(never)]
fn sets_by_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    remaining: PaymentCost<L>,
) -> Result<Vec<PaymentCost<L>>, Full> {
    let colored = |cost: &PaymentCost<L>| {
        (cost.symbols[..5].iter()).fold(0u64, |all, &n| all.saturating_add(n.to_u64()))
    };
    let own = total_by_symbol(s, t, entry, c, 0)?;
    // Another colored symbol, which some effect added, may be what mana of its color paid for.
    if colored(&own) > 0 {
        return Ok(vec![]);
    }
    let Some(spell) = entry.spell() else {
        return Ok(vec![]);
    };
    let spent = s.colors_spent(spell.slot);
    let on_x = colored(&with_reserved_x(s, t, entry, c, own)?);
    let left = colored(&remaining).saturating_add(remaining.generic.to_u64());
    let mut ways = Vec::new();
    for set in 0..1u8 << COLORS {
        let missing = set & !spent;
        if u64::from(set.count_ones()) != on_x || u64::from(missing.count_ones()) > left {
            continue;
        }
        let mut way = remaining;
        for (color, symbols) in way.symbols.iter_mut().take(5).enumerate() {
            *symbols = L::Mana::from(missing >> color & 1);
        }
        way.generic =
            L::Mana::try_from_u64(left - u64::from(missing.count_ones())).ok_or_else(Full::here)?;
        if !ways.contains(&way) {
            ways.push(way);
        }
    }
    Ok(ways)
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
    if entry.spell().is_some() {
        let own = total_by_symbol(s, t, entry, &unpaid, 0)?;
        let all = with_reserved_x(s, t, entry, &unpaid, own)?;
        return Ok(
            u8::try_from(all.symbols_of(color).saturating_sub(own.symbols_of(color)))
                .unwrap_or(u8::MAX),
        );
    }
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

/// The costs to try first for the spell on top of the stack where its caster may spend other mana
/// on its colored symbols, the most mana of the color it counts on X first. There a symbol of that
/// color does not ask for that color ([`most_counted_first`]), so these ask for it after the
/// permission has changed the rest of `cost`, and are paid with each mana as its own color: "this
/// affects only how the player may pay a cost" (see [CR 609.4b]). Empty without a permission.
///
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
#[cold]
#[inline(never)]
pub(in crate::casting) fn counted_despite_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<Vec<PaymentCost<L>>, Full> {
    let Some(entry) = s.stack().last() else {
        return Ok(Vec::new());
    };
    let (Some((color, pair)), Some(spell)) = (counted(t, entry), entry.spell()) else {
        return Ok(Vec::new());
    };
    let color_as = match Spends::of_spell(s, t, spell) {
        Spends::AsPrinted => return Ok(Vec::new()),
        // Mana of another color than this one pays none of its symbols.
        Spends::OnlyAs(only) if only != color => return Ok(Vec::new()),
        Spends::ColorAs { from, to } => Some((from, to)),
        Spends::Colorless
        | Spends::SnowAnyColor
        | Spends::AnyColor
        | Spends::OnlyAs(_)
        | Spends::OwnAnyType { .. }
        | Spends::AnyType => None,
    };
    let on_x = with_reserved_x(s, t, entry, c, total_by_symbol(s, t, entry, c, 0)?)?
        .hybrid
        .count(pair);
    let either = cost.hybrid.count(pair);
    let generic = cost.generic.to_u64();
    let mut ways = Vec::new();
    for n in (1..=on_x.min(either.saturating_add(generic))).rev() {
        let mut rest = cost;
        let hybrid = n.min(either);
        rest.hybrid = (cost.hybrid.try_with_count(pair, either - hybrid)).ok_or_else(Full::here)?;
        rest.generic = L::Mana::try_from_u64(generic - (n - hybrid)).ok_or_else(Full::here)?;
        let asking = |mut way: PaymentCost<L>| {
            let symbols = &mut way.symbols[color.index()];
            let total: u64 = (*symbols).into();
            *symbols = (total.checked_add(n))
                .and_then(|total| total.try_into().ok())
                .ok_or_else(Full::here)?;
            Ok::<_, Full>(way)
        };
        match color_as {
            Some((from, to)) => {
                for way in rest.ways_with_color_as(from, to) {
                    ways.push(asking(way)?);
                }
            }
            None => ways.push(asking(rest)?),
        }
    }
    Ok(ways)
}

/// Keeps for the spell on top of the stack how much of the mana spent on it so far was spent on its
/// {X}, of the color it counts ([`State::number_for_spell`]): what is left of that color once it has
/// paid the symbols of the color that no other mana spent could pay, and no more than X asks for. What each kind of mana was spent as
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
    let cost = with_reserved_x(s, t, entry, c, total_by_symbol(s, t, entry, c, 0)?)?;
    let own: u64 = cost.symbols[color.index()].into();
    let spent = u64::from(s.color_spent(spell.slot, color));
    let needed = own.saturating_sub(others_paying(s, t, spell, color));
    let on_x = spent.saturating_sub(needed).min(cost.hybrid.count(pair));
    let more = on_x.saturating_sub(s.number_for_spell(spell.slot).to_u64());
    let more = L::Count::try_from_u64(more).ok_or_else(Full::here)?;
    s.add_number_for_spell(spell.slot, more)
}

/// How much of the mana spent on `spell`, of other colors than `color`, may have paid its symbols of
/// `color`, as a permission to spend mana as though it were mana of another color says.
fn others_paying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    color: ManaColor,
) -> u64 {
    let spent = |other| u64::from(s.color_spent(spell.slot, other));
    match Spends::of_spell(s, t, spell) {
        // Any mana does, so the mana of the color is free for X.
        Spends::AnyColor | Spends::AnyType => u64::MAX,
        Spends::OwnAnyType { symbols, .. } => u64::from(symbols[color.index()]),
        Spends::Colorless => spent(ManaColor::Colorless),
        Spends::ColorAs { from, to } if from != color && to.0 & (1 << color.index()) != 0 => {
            spent(from)
        }
        Spends::OnlyAs(only) if only != color => spent(only),
        // Which of the mana spent came from snow sources is not kept.
        Spends::AsPrinted | Spends::SnowAnyColor | Spends::ColorAs { .. } | Spends::OnlyAs(_) => 0,
    }
}

/// Whether the spell `entry` counts the mana of a color spent on its {X}.
#[inline]
pub(in crate::casting) fn counts<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::SpendOnlyOnX) && t.can(Capability::ManaSpent) && counted(t, entry).is_some()
}
