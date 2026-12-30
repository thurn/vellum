//! What a spell or ability costs (CR 601.2f, CR 601.2h): its casting options, X and the total
//! cost.
//!
//! Implements: CR 107.3b, CR 118.6, CR 118.6a, CR 118.9a, CR 702.102c, CR 702.103a, CR 702.103d, CR 702.162a, CR 702.185a

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, Castings, Chosen, CostAction, Face, FaceIx, KeyedGrants, ManaCost, Words,
};
use crate::continuous::ability_cost;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{
    CastKind, CastStep, Casting, ObjectRef, OutletPayment, Pending, RuleKind, StackEntry,
    StackItem, State, Zone,
};
use crate::table::{Capability, GameTable};
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::any_mana::Spends;
use super::legal::{granter_spent, only_for_mayhem, spent_by_cost};
use super::steps::top;
use super::targets::source_of;

mod activations;
pub(super) mod defined_x;
mod exiled;
mod foretell;
mod modes;
mod only;
mod options;
mod payability;
mod picks;
mod reductions;
mod restricted_x;
mod x_range;
pub use activations::{activation_costs_nothing, activation_mana};
pub(super) use activations::{
    activation_mana_at, activation_mana_choosing, lock_activation_changes, lock_aimed_reduction,
    lock_reduction, with_aimed_increase,
};
pub use exiled::cost_from_exile;
pub(super) use foretell::foretold_sets;
pub(super) use modes::add_mode_costs;
use modes::chosen_mode_cost;
pub(super) use only::only_sets;
use options::option_sets_for;
pub(super) use options::{From, Only, option_sets, window_sets};
pub(super) use payability::Payability;
pub(super) use picks::{graveyard_start, remember_cost_pick};
use reductions::optional_spell_cost;
pub(super) use restricted_x::{
    counts, lacks_chosen_color, most_counted_first, note_counted, symbols_of_x,
};
pub(crate) use x_range::{spell_least_x, within_x_max, x_range_start};

/// Whether the spell of `entry`, cast with no payment of its mana cost if `free`, announces
/// an X ([`x_range_start`]) after its modes, or a modal activated ability does. The X of any other
/// ability is asked before anything else.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(super) fn announces_x<L: Layout>(t: &GameTable, entry: &StackEntry<L>, free: bool) -> bool {
    match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => x_range_start(t.def(card).face(face), costs, t.keyed_grants(), free).is_some(),
        StackItem::Activated { .. } => {
            !free
                && (entry.ability_in(t)).is_some_and(|ability| {
                    ability.modes().is_some() && ability.cost().announces_x()
                })
        }
        StackItem::Triggered { .. } => false,
    }
}

/// A spell's total cost ([CR 601.2f]), the one place it is found, in the rule's order: "The
/// total cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
/// additional costs and cost increases, and minus all cost reductions." Then the effects that
/// set a minimum, which affect the total directly, last. `increase` is the generic mana of a
/// permission's cost increase, read of the permission before the spell is cast and of the
/// cost changes on the spell after; the rule changes in force add theirs
/// ([`rule_change::spell_cost`]). X counts at its announced value.
///
/// The total is locked in ([CR 601.2f]): "Once the total cost is determined, any effects that
/// directly affect the total cost are applied. Then the resulting total cost becomes 'locked
/// in.'" If a mana ability changes the battlefield during payment, [`total_cost`] keeps
/// the cost determined before that activation.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[allow(clippy::too_many_arguments)]
#[inline]
pub(super) fn base_spell_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    increase: u64,
    free: bool,
) -> ManaCost<u64> {
    let cost = if costs.is_empty() {
        mana_cost(face, free).map_generic(u64::from)
    } else {
        with_options(face, costs, t.keyed_grants(), free, x)
    };
    let increase = if t.can(Capability::PricesByGraveyard) {
        increase.saturating_add(super::parts::graveyard::mana(
            s, t, player, spell, face, costs,
        ))
    } else {
        increase
    };
    ManaCost {
        generic: cost
            .generic
            .saturating_add(increase)
            .saturating_add(u64::from(cost.x).saturating_mul(x)),
        x: 0,
        ..cost
    }
}

/// [`base_spell_cost`] with the rule changes in force, and with strive's increase for each of
/// its `targets` beyond the first ([`super::strive`]), once the Phyrexian symbols the casting
/// `c` chose to pay with life, if it has chosen, are gone (`phyrexian::paying_life`).
///
/// `raise` is the generic mana that targets not chosen yet would add, or take away where it is
/// negative. It is one more increase or reduction, so it comes before a minimum (see
/// [CR 601.2f]).
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[allow(clippy::too_many_arguments)]
#[inline]
pub(super) fn spell_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    increase: u64,
    free: bool,
    c: &Casting<L>,
    targets: usize,
    raise: i64,
) -> Result<PaymentCost<L>, Full> {
    let increase = increase.saturating_add(u64::try_from(raise).unwrap_or(0));
    let less = if raise < 0 { raise.unsigned_abs() } else { 0 };
    let mut cost = base_spell_cost(s, t, player, spell, face, costs, x, increase, free);
    if !face.additional_cost.is_empty() {
        cost = super::cost_choice::with_spell_choice(face, c, cost, x);
    }
    if t.can(Capability::CostedModes) {
        cost = chosen_mode_cost(s, spell, face, costs, cost);
    }
    if t.can(Capability::Splice) {
        cost = super::splice::add_costs(s, t, spell, cost);
    }
    if t.can(Capability::SelfCostReduction) {
        cost = super::strive::add_costs(face, targets, cost);
    }
    let extra_rules = t.can(Capability::Replicate)
        && ((!t.rules_of(RuleKind::PayMoreForCounters).is_empty()
            && s.paid_counters_total(spell) != 0)
            || (!t.rules_of(RuleKind::GrantReplicate).is_empty()
                && s.granted_replicate_total(spell) != 0)
            || s.times_paid_total(spell) != 0);
    let optional = u64::from(cost.phyrexian()) | c.replicates.to_u64() | u64::from(extra_rules);
    if optional | c.activation_reduction.to_u64() | less != 0 {
        return optional_spell_cost(s, t, player, spell, face, costs, x, cost, c, less);
    }
    fit_cost::<L>(rule_change::spell_cost(
        s, t, player, spell, face, costs, x, cost,
    )?)
}

/// Checks the adjusted generic requirement after decreases and the minimum have applied.
#[inline]
pub(super) fn fit_cost<L: Layout>(cost: ManaCost<u64>) -> Result<PaymentCost<L>, Full> {
    let generic = fit_generic::<L>(&cost)?;
    Ok(L::Mana::from_printed(cost.map_generic(|_| generic)))
}

#[inline]
fn fit_generic<L: Layout>(cost: &ManaCost<u64, impl SymbolCount>) -> Result<L::Mana, Full> {
    let generic = i64::try_from(cost.generic).map_err(|_| Full::here())?;
    let generic = L::Mana::try_from_i64(generic).ok_or(Full::here())?;
    if std::mem::size_of::<L::Mana>() > 1
        && generic
            .to_u64()
            .checked_add(cost.payment_symbols())
            .is_none()
    {
        return Err(Full::here());
    }
    Ok(generic)
}

/// `cost`, the total cost of the spell `object` that `c` casts, with its symbols paid by the mana that
/// may be spent on it ([`Spends`]). A cost whose Phyrexian symbols are not yet chosen keeps them, to be
/// paid with life or with mana.
#[inline]
pub(super) fn with_any_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    object: ObjectRef<L>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    let spends = Spends::of_spell(s, t, object);
    if spends == Spends::AsPrinted || cost.phyrexian() != 0 {
        Ok(cost)
    } else {
        spends.on_payment(s, t, c.player, cost, || {
            crate::mana::Paying::of_cast(s, t, top(s), c)
        })
    }
}

fn mana_cost(face: &Face, free: bool) -> ManaCost {
    if free {
        ManaCost::NONE
    } else if !face.has_mana_cost && vellum_card::is_face_down_face(face) {
        // See CR 702.37c: "pay {3} rather than pay its mana cost."
        ManaCost::generic(3)
    } else {
        // CR 702.102c: "The total cost of a fused split spell includes the mana cost of
        // each half." Its combined characteristics provide that mana cost.
        face.cost
    }
}

/// The mana or alternative cost plus any chosen additional costs, with the value `x` announced for
/// each {X} among its generic mana. Keep the option scans out of
/// the common path, which pays the mana cost directly.
#[cold]
#[inline(never)]
fn with_options(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
    free: bool,
    x: u64,
) -> ManaCost<u64> {
    let mut cost = mana_cost(face, free);
    for o in costs.paid(face, grants) {
        if o.is_alternative() {
            cost = o.cost();
        }
    }
    let mut generic = u64::from(cost.generic);
    cost.generic = 0;
    for o in costs.paid(face, grants).filter(|o| !o.is_alternative()) {
        cost = cost.plus(o.cost());
        generic += u64::from(cost.generic);
        cost.generic = 0;
    }
    let mut announced = u64::from(cost.x).saturating_mul(x);
    if let Some(less) = (costs.granted_keyed())
        .and_then(|number| grants.get(number))
        .and_then(|grant| {
            if grant.keyword == vellum_card::GrantedKeyword::Foretell {
                Some(2u64)
            } else if let vellum_card::GrantedKeyword::MiracleReduced(less) = grant.keyword {
                Some(u64::from(less))
            } else {
                None
            }
        })
    {
        // "Any X in its mana cost or in any alternative cost ... equals the announced value" (see CR
        // 107.3a), so what the printed generic mana left of the reduction comes off the mana for X.
        let left = less.saturating_sub(face.cost.generic.into());
        announced -= left
            .min(u64::from(face.cost.x).saturating_mul(x))
            .min(announced);
    }
    ManaCost {
        x: 0,
        ..cost.map_generic(|_| generic.saturating_add(announced))
    }
}

/// The mana still to pay for the spell or ability being cast, once X is announced: its total
/// cost, less the generic mana objects paid for rather than mana ([`Casting::substituted`])
/// and the colored mana creatures paid for convoke ([`Casting::paid_colors`]). While another player
/// pays for assist it is what they undertook to pay ([`Casting::assisting`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
pub(super) fn total_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Result<PaymentCost<L>, Full> {
    // CR 601.2f: "Then the resulting total cost becomes 'locked in.'" Mana abilities
    // can remove a cost reduction before the player chooses a plan (see CR 601.2g).
    if let CastStep::PlanAfterMana { cost }
    | CastStep::Outlet {
        payment: OutletPayment::Plan(cost),
        ..
    } = c.step
    {
        return Ok(cost);
    }
    if let Some(generic) = c.assisting() {
        return Ok(PaymentCost::<L> {
            generic: L::Mana::from(generic),
            ..PaymentCost::<L>::default()
        });
    }
    total_cost_with(s, t, entry, c, 0)
}

/// [`total_cost`] as it would be with `more` targets announced for a spell beyond those it
/// has, which only a strive cost reads ([`super::strive`]).
#[inline]
pub(super) fn total_cost_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
) -> Result<PaymentCost<L>, Full> {
    total_cost_raised(s, t, entry, c, more, 0)
}

/// [`total_cost_with`] as it would be once targets not chosen yet add `raise` generic mana to a
/// spell, or take it away where it is negative ([`spell_cost`]).
#[inline]
pub(super) fn total_cost_raised<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
    raise: i64,
) -> Result<PaymentCost<L>, Full> {
    let cost = raised_by_symbol(s, t, entry, c, more, raise)?;
    match entry.item {
        StackItem::Spell { object, .. } => as_mana_pays(s, t, object, c, cost),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => Ok(cost),
    }
}

/// `cost`, the total cost of the spell `object` that `c` casts by its own symbols, as mana pays it
/// ([`with_any_mana`]).
#[inline]
pub(super) fn as_mana_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    if super::color_for_life::undecided(s, t, c) {
        Ok(cost)
    } else {
        with_any_mana(s, t, c, object, cost)
    }
}

/// [`total_cost_with`] by the symbols of the cost, whatever mana may be spent on them: what
/// creatures and cards pay ([`super::for_objects`]).
#[inline]
pub(super) fn total_by_symbol<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
) -> Result<PaymentCost<L>, Full> {
    raised_by_symbol(s, t, entry, c, more, 0)
}

/// [`total_by_symbol`] with the `raise` of [`total_cost_raised`], which only a spell has.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
fn raised_by_symbol<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
    raise: i64,
) -> Result<PaymentCost<L>, Full> {
    let face = t.def(entry.card()).face(entry.face());
    Ok(match (entry.item, entry.ability()) {
        (StackItem::Spell { object, costs, .. }, _) => {
            let mut increase = s.cost_increase(object);
            if State::<L>::KEEPS_COMMAND_ZONE && c.from == Zone::Command {
                increase += super::commander::tax(s, t, object.slot);
            }
            let targets = Queue::as_slice(&entry.targets).len() + usize::from(more);
            let mut cost = spell_cost(
                s,
                t,
                c.player,
                object.slot,
                face,
                costs,
                entry.x.to_u64(),
                increase,
                c.free(),
                c,
                targets,
                raise,
            )?;
            if t.can(Capability::Phyrexian) {
                cost = super::life_for_less::left_of_spell(s, t, entry, object, cost)?;
                cost = super::color_for_life::left_of_spell(c, cost);
            }
            // Cards delve exiled pay for generic mana of the locked-in total (see CR 702.66a),
            // as do creatures tapped for convoke (see CR 702.51a) and artifacts tapped for
            // improvise (see CR 702.126a), and creatures convoke tapped pay for symbols of
            // their colors.
            if cost.hybrid.has_monocolored() {
                cost = super::convoke::after_paying_monocolored::<L>(cost, c);
            } else {
                cost.generic -= L::Mana::from(c.substituted);
            }
            // Convoke's creatures may have paid for symbols that X reserved.
            if t.can(Capability::SpendOnlyOnX)
                && (face.x_mana().is_some() || face.x_colors().is_some())
            {
                restricted_x::reserve::<L>(face, entry.x.to_u64(), &mut cost)?;
            }
            less_symbols_paid::<L>(&mut cost, c);
            cost
        }
        (_, Some(ability)) => {
            let a = face.ability(ability);
            let mut cost = activations::before_reductions(s, t, entry, c, a);
            let mut reduction = 0;
            if t.can(Capability::AbilityCostReduction) {
                reduction = activations::reduction(s, t, entry, c, a, cost)?;
                cost = ability_cost::reduced(cost, reduction);
            }
            if let Some((color, symbols)) = c.life_for() {
                cost = cost.paying_life_of(color, symbols);
            }
            if cost.hybrid.has_monocolored() {
                cost = crate::mana::paying_generic(cost, c.substituted.into());
            } else {
                cost.generic -= u64::from(c.substituted);
            }
            let mut cost = fit_cost::<L>(cost)?;
            less_symbols_paid::<L>(&mut cost, c);
            if t.can(Capability::SpendOnlyOnX) && !c.pays_nothing() {
                activations::restrict_x(&mut cost, a.cost(), entry.x.to_u64(), reduction)?;
            }
            if t.can(Capability::SpendOnlyOnX)
                && let Some(source) = entry.source()
            {
                restricted_x::ask_for_chosen_color(s, source.slot, a, &mut cost)?;
            }
            cost
        }
        (_, None) => unreachable!("an ability's entry names its ability"),
    })
}

/// Takes from `cost` the colored and hybrid symbols that creatures were tapped to pay
/// ([`Casting::paid_colors`], [`Casting::paid_hybrid`]).
#[inline]
fn less_symbols_paid<L: Layout>(cost: &mut PaymentCost<L>, c: &Casting<L>) {
    if c.paid_colors != 0 {
        for (color, symbols) in cost.symbols.iter_mut().take(5).enumerate() {
            *symbols -= L::Mana::from(c.paid(color));
        }
    }
    if !c.paid_hybrid.is_empty() {
        cost.hybrid = cost.hybrid.after_paying(c.paid_hybrid);
    }
}

/// What casting the card in `slot` from its owner's hand would cost now, when the rule
/// changes in force make that differ from its mana cost, as affinity for artifacts does, or
/// what casting it from the graveyard would, when mayhem is the only way (see CR 702.187b);
/// none otherwise. A game without a rule change of that kind and without mayhem reads
/// nothing. X stays a symbol.
/// [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
/// cost increases, and minus all cost reductions."
#[inline]
pub fn cost_in_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<ManaCost<u64>> {
    if !costs_in_hand_change(t) {
        return None;
    }
    changed_cost_in_hand(s, t, slot)
}

/// Whether [`cost_in_hand`] can say a cost in this game: some card of it changes what spells
/// cost, or has mayhem. Otherwise it is none for every card.
#[inline]
pub fn costs_in_hand_change(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::SpellCost).is_empty() || t.can(Capability::Mayhem)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the card in hand shows the cost of its face up, the one the client draws"
)]
fn changed_cost_in_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<ManaCost<u64>> {
    let object = s.object(slot);
    if object.zone() == Zone::Graveyard && t.can(Capability::Mayhem) {
        let (player, face, cost) = only_for_mayhem(s, t, slot)?;
        let cost = cost.map_generic(u64::from);
        return rule_change::spell_cost(s, t, player, slot, face, Castings::NONE, 0, cost).ok();
    }
    if object.zone() != Zone::Hand {
        return None;
    }
    let player = object.owner()?;
    let face = s.copiable(slot).face(t);
    let printed = face.cost.map_generic(u64::from);
    let cost =
        rule_change::spell_cost(s, t, player, slot, face, Castings::NONE, 0, printed).ok()?;
    (cost != printed).then_some(cost)
}

/// Preview the mana with X still a symbol ([CR 601.2f], "plus all additional costs and
/// cost increases"). A kicker chooser and a cost counted in graveyard cards need a
/// total even when no other card changes the cost.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[allow(
    clippy::disallowed_methods,
    reason = "the face being cast, which the candidate names"
)]
pub fn changed_cost_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (face, costs): (FaceIx, Castings),
) -> Option<ManaCost<u64>> {
    let face = t.def(s.card_behind(slot)?).face(face);
    let kicker = face.counts_kicks();
    let changes =
        !t.rules_of(RuleKind::SpellCost).is_empty() || t.can(Capability::PricesByGraveyard);
    if !kicker && !changes {
        return None;
    }
    let mut base = base_spell_cost(s, t, player, slot, face, costs, 0, 0, costs.is_free());
    let mut printed = face.cost;
    for option in costs.paid(face, t.keyed_grants()) {
        if option.is_alternative() {
            printed = option.cost();
        } else if let vellum_card::CastingOption::Kicker { cost, .. } = option {
            base.x = base.x.saturating_add(cost.x);
        }
    }
    base.x = base.x.saturating_add(printed.x);
    let cost = rule_change::spell_cost(s, t, player, slot, face, costs, 0, base).ok()?;
    (kicker
        || cost != printed.map_generic(u64::from)
        || (t.can(Capability::PricesByGraveyard)
            && face
                .cost_parts(costs, t.keyed_grants())
                .any(|part| matches!(part, vellum_card::CostPart::ManaForOthersInGraveyard(_)))))
    .then_some(cost)
}

/// The chosen-object cost the caster is paying and the words it reads through.
pub fn chosen_cost_being_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(CostAction, &'static Chosen, Words)> {
    if let Pending::Outlet {
        slot,
        ability,
        paid,
    } = s.pending()
    {
        return outlet_evidence(s, t, *slot, *ability, paid.ended);
    }
    if let Pending::ManaAction(action) = s.pending() {
        return crate::mana::tapping_x_for_mana(s, t, action);
    }
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if let CastStep::Outlet {
        slot,
        ability,
        paid,
        ..
    } = c.step
    {
        return outlet_evidence(s, t, slot, ability, paid.ended);
    }
    let entry = top(s);
    if matches!(c.step, CastStep::Reduced) {
        if super::parts::paid_card::of_entry(t, entry) {
            let (action, chosen) = super::parts::paid_card::part(entry.ability_in(t)?)?;
            return Some((action, chosen, s.entry_words(entry)));
        }
        let (action, chosen) = super::x_from_cost::part_of(t, entry)?;
        return Some((action, chosen, s.entry_words(entry)));
    }
    if !matches!(c.step, CastStep::Objects(_)) {
        return None;
    }
    if !super::parts::pays_with_objects(s, t, entry, c) {
        return None;
    }
    let (action, chosen) = super::parts::part_being_paid(s, t, entry, c);
    Some((action, chosen, s.entry_words(entry)))
}

/// The part of an outlet mana ability's cost that collects evidence, while its controller chooses
/// the cards ([`crate::table::OutletCost::Evidence`]).
fn outlet_evidence<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: crate::card::ObjectAbility,
    ended: bool,
) -> Option<(CostAction, &'static Chosen, Words)> {
    if ended {
        return None;
    }
    let (_, printed) = s.abilities(t, slot).find(|&(a, _)| a == ability)?;
    let part = (printed.cost().parts().iter()).find(|part| part.evidence().is_some())?;
    let vellum_card::CostPart::Chosen(action, chosen) = part else {
        return None;
    };
    Some((*action, chosen, s.ability_words(t, slot, ability)))
}

/// The objects that the additional cost being paid has its payer choose among, as "a creature
/// you control or a warped creature card you own in exile" ([`vellum_card::CostPart::Choose`]),
/// and the words it reads through.
pub fn objects_being_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(&'static vellum_card::Objects, Words)> {
    let (CostAction::Choose, ..) = chosen_cost_being_paid(s, t)? else {
        return None;
    };
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    let entry = top(s);
    Some((
        super::parts::chosen_among(s, t, entry, c)?,
        s.entry_words(entry),
    ))
}

/// Whether the caster is choosing the permanent for the spell's emerge cost, the creature for
/// its harmonize cost (see CR 702.180b), or a permanent to sacrifice for a lower cost. See CR 702.119c, "You choose which
/// permanent to sacrifice as you choose to pay a spell's emerge cost (see rule 601.2b), and you
/// sacrifice that permanent as you pay the total cost (see rule 601.2h)."
pub fn choosing_emerge_sacrifice<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    matches!(s.pending(), Pending::Casting(c)
        if matches!(c.step, CastStep::Reduced) && c.kind != CastKind::Activation
            && !(t.can(Capability::XTargets) && super::x_from_cost::of_entry(t, top(s))))
}

/// Apply the same alternative cost when previewing X and when announcing it.
/// With an alternative cost without X, "the only legal choice for X is 0"
/// (CR 107.3b). A positive X keeps the printed cost.
#[inline]
pub(super) fn apply_free_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    x: L::Count,
) {
    if x.is_zero() && super::cost_choice::offered_free(s, t, top(s)).is_some() {
        c.pay_nothing();
    }
}

/// The total mana cost of the spell or ability being cast were its X announced as `x`; none
/// when nothing is being cast.
/// [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
/// cost increases, and minus all cost reductions."
pub fn cost_being_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: L::Count,
) -> Option<PaymentCost<L>> {
    match *s.pending() {
        Pending::Casting(mut c) => {
            if c.step == CastStep::X {
                apply_free_x(s, t, &mut c, x);
            }
            let entry = StackEntry {
                x,
                ..top(s).clone()
            };
            total_cost(s, t, &entry, &c).ok()
        }
        Pending::None
        | Pending::PlayOrDraw { .. }
        | Pending::Mulligans
        | Pending::Discard(_)
        | Pending::LegendRule { .. }
        | Pending::EnterPayingLife { .. }
        | Pending::DeclareAttackers { .. }
        | Pending::DeclareBlockers { .. }
        | Pending::CombatDamage { .. }
        | Pending::ExactCombatDamage(_)
        | Pending::Resolving(_)
        | Pending::StepActions(_)
        | Pending::TurnStart(_)
        | Pending::ReplacingLoss(_)
        | Pending::Returning(_)
        | Pending::TurningFaceUp { .. }
        | Pending::OrderEntered { .. }
        | Pending::EnterChoosing { .. }
        | Pending::EnterPaying { .. }
        | Pending::EnterCopying { .. }
        | Pending::ManaAction(_)
        | Pending::ManaColor { .. }
        | Pending::Outlet { .. }
        | Pending::ManaType(_)
        | Pending::ManaPrice { .. }
        | Pending::Companion { .. }
        | Pending::CommanderColor { .. }
        | Pending::CompanionPayment { .. }
        | Pending::CancelDelayedPayment { .. }
        | Pending::EndEffectPayment { .. }
        | Pending::UnlockingDoor { .. }
        | Pending::PlottingTop { .. }
        | Pending::PayingToAttack { .. }
        | Pending::PayingPartsToAttack { .. }
        | Pending::PayingPartsToBlock { .. }
        | Pending::ColorForLife(_)
        | Pending::PayingToBlock { .. }
        | Pending::AgreeToBlock { .. }
        | Pending::AgreeToAttack
        | Pending::ArrangePiles { .. }
        | Pending::CommandZone { .. }
        | Pending::Exert { .. }
        | Pending::Enlist { .. }
        | Pending::KeepTapped { .. }
        | Pending::LimitUntap { .. }
        | Pending::UntapOfType { .. }
        | Pending::ReplaceDestruction { .. }
        | Pending::ChooseSector { .. }
        | Pending::ChooseProtector { .. } => None,
    }
}

/// Whether the player casting the spell or ability in progress could pay its whole total cost
/// with what they have now, as when it was offered; false when nothing is being cast. It reads
/// the whole total cost even once part of it is paid, so after payment begins it is usually
/// false. The engine checks this only when it offers a cast, so a caller that edits a state in
/// the middle of a cast (a benchmark replacing cards with stand-ins) asks it again. A cost too
/// large to count is taken as payable.
/// [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
pub fn cast_payable<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let Pending::Casting(c) = s.pending() else {
        return false;
    };
    let entry = top(s);
    let Ok(cost) = total_cost(s, t, entry, c) else {
        return true;
    };
    // What is still to be given up for a lower cost reduces it too.
    Payability::of(s, t, entry)
        .covers(s, t, c, entry, cost)
        .and_then(|pays| {
            Ok(pays
                || (t.can(Capability::UsesPermanentToCast)
                    && super::reduced::pays(s, t, c, entry, 0)?)
                || super::given_replicate::still_payable(s, t, c)?)
        })
        .unwrap_or(true)
}

/// `spent` with the permanent the cost of `ability` exiles, taps or sacrifices because it granted
/// the ability ([`vellum_card::CostPart::Granter`]), where it pays no mana ([`granter_spent`])
/// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn keep_granter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
    mut spent: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if ability.cost().takes_granter()
        && let StackItem::Activated {
            paid: Some(granter),
            ..
        } = entry.item
        && granter_spent(s, t, granter.slot, ability)
    {
        spent.insert(granter.slot);
    }
    spent
}

/// What may not be spent paying for the entry being cast, before its other costs are paid: a
/// source that pays with itself, or a permanent chosen for a spell's emerge cost whose mana
/// abilities would move it, or for its harmonize cost ([`super::reduced::kept`]).
pub(super) fn spent_by_entry<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Bitboard<L::Slot> {
    match source_of(entry) {
        Some(source) => {
            let ability = entry.ability_in(t).expect("an ability's entry");
            let mut spent = spent_by_cost(s, t, source, ability);
            if t.can(Capability::XTargets)
                && let Some(card) = super::x_from_cost::to_discard(s, ability, entry)
            {
                spent.insert(card);
            }
            if t.can(Capability::ReadsGranter) {
                keep_granter(s, t, entry, ability, spent)
            } else {
                spent
            }
        }
        None if t.can(Capability::UsesPermanentToCast) => super::reduced::kept(s, t, entry),
        None => Bitboard::EMPTY,
    }
}
