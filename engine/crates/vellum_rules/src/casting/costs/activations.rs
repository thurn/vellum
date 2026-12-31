//! What activating an ability costs: the increases and reductions of its mana, read as the
//! activation starts and kept until it is paid.
//!
//! CR 601.2f belongs to the parent module.
//!
//! Implements: none. It finds the changes that the parent module's total cost counts.

use vellum_card::mana::{Hybrid, HybridCounts as _};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::{Ability, Cost, ManaCost};
use crate::casting::{cost_choice, own_mana_cost};
use crate::continuous::ability_cost::Reductions;
use crate::continuous::spell_cost::Raise;
use crate::continuous::{ability_cost, rule_change};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CastKind, CastStep, Casting, StackEntry, State};
use crate::table::{Capability, GameTable};

use super::restricted_x;

/// The mana in the cost of activating `a`, the ability `entry` that `c` puts on the stack, X at
/// its announced value, with the increases and before the reductions of generic mana (see
/// CR 601.2f). The ability's own reduction on a condition, which takes symbols too, is taken
/// off already ([`less_mana`]).
#[inline]
pub(super) fn before_reductions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    a: &Ability,
) -> ManaCost<u64> {
    let mut printed = own_mana_cost::of_entry(s, t, entry, a);
    if c.pays_nothing() {
        printed = ManaCost::NONE;
    } else if c.cost_choice().is_some() {
        printed = cost_choice::with_ability_choice(a.cost(), c, printed);
    }
    // Increases before reductions (see CR 601.2f), as they were when the activation began.
    let mut more = c.activation_increase().to_u64();
    if c.mana_reduced() {
        printed = less_mana(a, printed, std::mem::take(&mut more));
    }
    let mut cost = printed.map_generic(|n| {
        (u64::from(n).saturating_add(more))
            .saturating_add(u64::from(printed.x).saturating_mul(entry.x.to_u64()))
    });
    // After the increases and X, so that they are reduced too.
    if t.can(Capability::AbilityCostReduction)
        && let Some(source) = entry.source().filter(|&o| s.is_current(o))
    {
        cost = super::super::power_up::powered_up(s, t, source.slot, a, cost);
    }
    if cost.phyrexian() > 0 {
        cost = super::super::phyrexian::paying_life(cost, c);
    }
    cost.x = 0;
    cost
}

/// The generic mana taken off `cost` ([`before_reductions`]) of the activation `c`. It is found
/// before any cost is paid ([`lock_reduction`]) and kept ([`Casting::activation_reduction`]).
/// While the player chooses X, it is found for the X that `entry` proposes, since a reduction
/// that must leave one mana counts the mana of X.
#[inline]
pub(super) fn reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    a: &Ability,
    cost: ManaCost<u64>,
) -> Result<u64, Full> {
    if matches!(c.step, CastStep::X) {
        current_reduction(s, t, entry, c, a, cost)
    } else {
        Ok(c.activation_reduction.to_u64())
    }
}

/// [`reduction`] as the game stands now, of the ability's own reduction and those static
/// abilities make, but not of those that read the targets ([`lock_aimed_reduction`]).
#[cold]
#[inline(never)]
fn current_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    a: &Ability,
    cost: ManaCost<u64>,
) -> Result<u64, Full> {
    let Some(source) = entry.source().filter(|&o| s.is_current(o)) else {
        return Ok(c.activation_reduction.to_u64());
    };
    let own = own_reduction(s, t, c.player, source.slot, a)?;
    let rules = ability_cost::reductions_of_begun(s, t, c.player, source.slot, a);
    Ok(ability_cost::reduction_of(cost, own, rules))
}

/// Keeps in `c` the reduction of what the activation on top of the stack costs, as announced so
/// far. A reduction that must leave one mana depends on all the mana of the cost, so this is
/// done as the activation starts, again once X is announced, and again once the player says
/// which Phyrexian symbols are paid with life. Each comes before the targets and before any
/// payment. Nothing for a spell.
#[inline]
pub(in crate::casting) fn lock_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    if c.kind == CastKind::Activation && t.can(Capability::AbilityCostReduction) {
        keep_reduction(s, t, c)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn keep_reduction<L: Layout>(s: &State<L>, t: &GameTable, c: &mut Casting<L>) -> Result<(), Full> {
    let entry = super::super::steps::top(s);
    if let Some(a) = entry.ability_in(t) {
        let cost = before_reductions(s, t, entry, c, a);
        let reduction = current_reduction(s, t, entry, c, a, cost)?;
        c.activation_reduction = L::Mana::try_from_u64(reduction).ok_or(Full::here())?;
    }
    Ok(())
}

/// The generic mana reduction before payment (see [CR 601.2f]). See [CR 118.7a]:
/// "Effects that reduce a cost by an amount of generic mana affect only the generic mana
/// component of that cost."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
#[cold]
#[inline(never)]
fn own_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> Result<u32, Full> {
    // What the target decides is added once it is chosen ([`lock_aimed_reduction`]).
    if ability.aimed_cost_reduction().is_some() {
        return Ok(0);
    }
    match ability.cost_reduction() {
        Some(amount) => crate::interpret::amount_for(s, t, slot, player, *amount),
        None => Ok(0),
    }
}

/// Whether `ability` of the object in `slot` costs `player` less mana now, by its own words
/// ([`Ability::costs_less_mana_if`]): "This ability costs {4}{B} less to activate if you've drawn
/// three or more cards this turn."
fn mana_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    ability
        .mana_reduction()
        .is_some_and(|less| crate::interpret::holds_for(s, t, slot, player, &less.condition))
}

/// `mana`, raised by `more` generic mana, less what `ability` takes off on its condition
/// ([`Ability::mana_reduction`]). A symbol the cost doesn't have takes generic mana instead (see
/// CR 118.7b).
fn less_mana(ability: &Ability, mana: ManaCost, more: u64) -> ManaCost {
    let more = u8::try_from(more).unwrap_or(u8::MAX);
    let raised = mana.map_generic(|n| n.saturating_add(more));
    (ability.mana_reduction()).map_or(raised, |less| raised.reduced_by(&less.mana))
}

/// Keeps in `c`, an activation that is beginning, what its cost is raised and reduced by
/// through payment. `c`'s ability is on top of the stack.
#[cold]
#[inline(never)]
pub(in crate::casting) fn lock_activation_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let player = c.player;
    let rules = ability_cost::reductions_of_begun(s, t, player, slot, ability);
    if rules.more > 0 {
        let more = L::Count::try_from_u64(rules.more.into()).ok_or(Full::here())?;
        c.set_activation_increase(more);
    }
    if mana_reduction(s, t, player, slot, ability) {
        c.reduce_mana();
    }
    keep_reduction(s, t, c)
}

/// `c` as it would be once targets not chosen yet, or just chosen, add `more` generic mana to
/// the activation on top of the stack: an increase comes before any reduction (see
/// [CR 601.2f]), so the reduction is found again.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
pub(in crate::casting) fn with_aimed_increase<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    more: u32,
) -> Result<Casting<L>, Full> {
    let mut c = *c;
    if more > 0 {
        let total = c.activation_increase().to_u64().saturating_add(more.into());
        c.set_activation_increase(L::Count::try_from_u64(total).ok_or(Full::here())?);
        keep_reduction(s, t, &mut c)?;
    }
    Ok(c)
}

/// Adds to the increase and the reduction `c` keeps through payment what reductions read from the targets take
/// add to and take off the activation on top of the stack, now that its targets are chosen: the
/// total cost is found after them and then locked in (see [CR 601.2f]).
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
pub(in crate::casting) fn lock_aimed_reduction<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let entry = super::super::steps::top(s);
    let Some(ability) = entry.ability_in(t) else {
        return Ok(());
    };
    if !ability_cost::may_be_aimed(t, ability) {
        return Ok(());
    }
    let Some(source) = entry.source().filter(|&o| s.is_current(o)) else {
        return Ok(());
    };
    let targets = super::super::targets::aimed::chosen_objects(entry);
    let more = ability_cost::aimed_increase(s, t, c.player, source.slot, ability, &targets);
    *c = with_aimed_increase(s, t, c, more)?;
    let less = ability_cost::aimed_reduction(s, t, c.player, source.slot, ability, &targets);
    if less > 0 {
        let total = c.activation_reduction.to_u64().saturating_add(less.into());
        c.activation_reduction = L::Mana::try_from_u64(total).ok_or(Full::here())?;
    }
    ability_cost::own_creature_aimed(s, t, c.player, &targets)
}

/// Whether `player` may pay {0} rather than the cost of `ability`, one without {X}, as they would
/// activate it now ([`vellum_card::EquipRule::FirstIsFree`],
/// [`vellum_card::CostedAbilities::free_costs`]).
#[inline]
pub fn activation_costs_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> bool {
    ability.cost().mana.x == 0 && rule_change::pays_nothing(s, t, player, source, ability)
}

/// The effective mana cost of an activation before a value for X has been chosen: X stays a
/// symbol, which the reductions leave. It has none of the mana of a choice of costs.
#[inline]
pub fn activation_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> Result<ManaCost, Full> {
    changed_mana(s, t, player, slot, ability, None, None)
}

/// The mana an activation costs with an X of `x` and `life` of its Phyrexian symbols paid with
/// life ([`activation_mana`]).
#[inline]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn activation_mana_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    x: u64,
    life: u8,
) -> Result<ManaCost, Full> {
    changed_mana(s, t, player, slot, ability, Some((x, life)), None)
}

/// [`activation_mana_at`] with no life paid, where the alternative at `choice` of the ability's
/// choice of costs is paid.
#[cold]
#[inline(never)]
pub(in crate::casting) fn activation_mana_choosing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    x: u64,
    choice: u8,
) -> Result<ManaCost, Full> {
    changed_mana(s, t, player, slot, ability, Some((x, 0)), Some(choice))
}

#[inline]
fn changed_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    with: Option<(u64, u8)>,
    choice: Option<u8>,
) -> Result<ManaCost, Full> {
    let mut cost = own_mana_cost::of(s, t, player, Some(s.object_ref(slot)), ability);
    if t.can(Capability::CostChoices) && ability.cost().pays_player_resources_or_chooses() {
        cost = match choice {
            Some(index) => {
                cost.plus(cost_choice::among(ability.cost().parts())[usize::from(index)].mana)
            }
            None if with.is_some() => {
                cost_choice::least_ability_cost(s, t, player, slot, ability, cost)
            }
            // The cost is only shown, with every alternative as it is written.
            None => cost,
        };
    }
    let reduces = t.can(Capability::AbilityCostReduction);
    // {0} makes an X of the cost 0 (see CR 107.3b), so before X is chosen the printed cost stands.
    let x_is_zero = with.map_or(ability.cost().mana.x == 0, |(x, _)| x == 0);
    if reduces && x_is_zero && rule_change::pays_nothing(s, t, player, slot, ability) {
        cost = ManaCost::NONE;
    }
    if let Some((x, _)) = with {
        cost = cost.with_x(x);
    }
    let life = with.map_or(0, |(_, life)| life);
    if !reduces {
        if life > 0 {
            cost = cost.paying_life(life);
        }
        if t.can(Capability::SpendOnlyOnX)
            && let Some((x, _)) = with
        {
            restrict_x(&mut cost, ability.cost(), x, 0)?;
            restricted_x::ask_for_chosen_color(s, slot, ability, &mut cost)?;
        }
        return Ok(cost);
    }
    let own = own_reduction(s, t, player, slot, ability)?;
    let rules = ability_cost::reductions(s, t, player, slot, ability);
    let less = mana_reduction(s, t, player, slot, ability);
    // The cost and what is taken off it, once the targets change it by `raise`.
    let changed = |raise: Raise| {
        let rules = Reductions {
            more: rules.more.saturating_add(raise.added),
            ..rules
        };
        let mut cost = rules.raised(cost);
        if less {
            cost = less_mana(ability, cost, 0);
        }
        cost = super::super::power_up::powered_up(s, t, slot, ability, cost.map_generic(u64::from))
            .map_generic(|n| u8::try_from(n).unwrap_or(u8::MAX));
        if life > 0 {
            cost = cost.paying_life(life);
        }
        let reduction = ability_cost::reduction_of(cost, own, rules)
            .saturating_add(raise.lowered().unsigned_abs());
        cost.generic = cost
            .generic
            .saturating_sub(u8::try_from(reduction).unwrap_or(u8::MAX));
        (cost, reduction)
    };
    // Before a target is chosen, the cost is the least that some legal targets leave.
    let raise = if ability_cost::may_be_aimed(t, ability) {
        let x = with.map_or(0, |(x, _)| x);
        let generic = |raise| changed(raise).0.generic;
        super::super::targets::aimed::cheapest(s, t, player, slot, ability, x, &generic)?
    } else {
        Raise::NONE
    };
    let (mut cost, reduction) = changed(raise);
    if t.can(Capability::SpendOnlyOnX)
        && let Some((x, _)) = with
    {
        restrict_x(&mut cost, ability.cost(), x, reduction)?;
        restricted_x::ask_for_chosen_color(s, slot, ability, &mut cost)?;
    }
    Ok(cost)
}

/// Reserve the required mana only when matching a payment. See [CR 107.4b]: "Numerical
/// symbols (such as {1}) and variable symbols (such as {X}) represent generic mana in costs."
/// See [CR 602.2b]: "The remainder of the process for activating an ability is identical to
/// the process for casting a spell listed in rules 601.2b–i." Under [CR 601.2f], "Then the
/// resulting total cost becomes 'locked in.'" Apply generic reductions to X first, leaving
/// increases payable with any mana. The mana solver pays the reserved amount before generic
/// mana, so a tax cannot take the last mana that could pay for X.
///
/// [CR 107.4b]: https://yawgatog.com/resources/magic-rules/#R1074b
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
pub(super) fn restrict_x<N: vellum_card::mana::SymbolCount>(
    cost: &mut ManaCost<N, N>,
    printed: &Cost,
    x: u64,
    reduction: u64,
) -> Result<(), Full> {
    let color = printed.spend_only_on_x();
    let colors = printed.spend_only_on_x_colors();
    if color.is_none() && colors.is_none() {
        return Ok(());
    }
    let announced = x.saturating_mul(printed.mana.x.into());
    let needed = announced.saturating_sub(reduction).min(cost.generic.into());
    if let Some(color) = color {
        let symbols = &mut cost.symbols[color.index()];
        let total = (*symbols)
            .into()
            .checked_add(needed)
            .ok_or_else(Full::here)?;
        *symbols = N::try_from(total).map_err(|_| Full::here())?;
    } else if let Some(pair) = colors.and_then(|colors| Hybrid::pair(colors.0)) {
        // Mana of either color pays for each, as it does for a hybrid symbol of the two.
        let total = cost.hybrid.count(pair).saturating_add(needed);
        cost.hybrid = (cost.hybrid.try_with_count(pair, total)).ok_or_else(Full::here)?;
    }
    cost.generic -= N::try_from(needed).map_err(|_| Full::here())?;
    Ok(())
}
