//! What a spell or ability costs (CR 601.2f, CR 601.2h): its casting options, X and the total
//! cost.
//!
//! Implements: CR 107.3b, CR 118.6, CR 118.6a, CR 118.9a, CR 702.102c, CR 702.103a, CR 702.103d, CR 702.185a

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, Castings, Chosen, CostAction, FACE_DOWN, Face, FaceIx, KeyedGrants, ManaCost, Types,
    Words,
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
use vellum_card::PermitStatus;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::legal::{only_for_mayhem, spent_by_cost};
use super::steps::top;
use super::targets::source_of;

mod foretell;
mod modes;
mod only;
mod options;
mod payability;
mod picks;
mod x_range;
pub(super) use foretell::foretold_sets;
pub(super) use modes::add_mode_costs;
use modes::chosen_mode_cost;
pub(super) use only::only_sets;
use options::option_sets_for;
pub(super) use options::{From, Only, option_sets, window_sets};
pub(super) use payability::Payability;
pub(super) use picks::{graveyard_start, remember_cost_pick};
pub(super) use x_range::x_range_start;

/// Whether the spell of `entry`, cast with no payment of its mana cost if `free`, announces
/// an X ([`x_range_start`]). An ability's X is asked before anything else.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(super) fn announces_x<L: Layout>(t: &GameTable, entry: &StackEntry<L>, free: bool) -> bool {
    match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => x_range_start(t.def(card).face(face), costs, t.keyed_grants(), free).is_some(),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => false,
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
pub(super) fn base_spell_cost(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
    x: u64,
    increase: u64,
    free: bool,
) -> ManaCost<u64> {
    let cost = if costs.is_empty() {
        mana_cost(face, free).map_generic(u64::from)
    } else {
        with_options(face, costs, grants, free)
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
) -> Result<PaymentCost<L>, Full> {
    let mut cost = base_spell_cost(face, costs, t.keyed_grants(), x, increase, free);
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
    if u64::from(cost.phyrexian()) | c.replicates.to_u64() | c.activation_reduction.to_u64() != 0 {
        return optional_spell_cost(s, t, player, spell, face, x, cost, c);
    }
    fit_cost::<L>(rule_change::spell_cost(s, t, player, spell, face, x, cost)?)
}

/// Include replicate's additional cost, and an emerge or harmonize cost's reduction by the mana
/// value or power of the permanent chosen for it ([`super::reduced`]), before applying spell
/// cost changes (see CR 601.2f).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn optional_spell_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    x: u64,
    cost: ManaCost<u64>,
    c: &Casting<L>,
) -> Result<PaymentCost<L>, Full> {
    let cost = super::phyrexian::paying_life(cost, c);
    let less = c.activation_reduction.to_u64();
    if c.replicates.is_zero() {
        let cost = rule_change::reduced_spell_cost(s, t, player, spell, face, x, cost, less)?;
        return fit_cost::<L>(cost);
    }

    let cost = super::replicate::add_cost::<L::Mana>(face, cost, c.replicates.to_u64())?;
    let cost = rule_change::reduced_spell_cost(s, t, player, spell, face, x, cost, less)?;
    let generic = fit_generic::<L>(&cost)?;
    Ok(cost.map_generic(|_| generic))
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

/// `cost`, the total cost of the spell `object`, with its symbols paid by mana of any type
/// where the permission it was cast under says so ([`CostChange::AnyType`](crate::state::CostChange::AnyType)). A cost whose
/// Phyrexian symbols are not yet chosen keeps them, to be paid with life or with mana.
#[inline]
pub(super) fn with_any_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    if t.can_either(Capability::AnyTypeMana, Capability::CastsExiled)
        && cost.phyrexian() == 0
        && s.paid_with_any_type(object)
    {
        any_type::<L>(cost)
    } else {
        Ok(cost)
    }
}

/// `cost` as a player pays it who may spend mana of any type for it: each colored, hybrid,
/// Phyrexian and colorless symbol is one mana of any type, as generic mana is (see CR 609.4b).
#[cold]
#[inline(never)]
pub(super) fn any_type<L: Layout>(cost: PaymentCost<L>) -> Result<PaymentCost<L>, Full> {
    let symbols = cost.payment_symbols();
    let generic = cost.generic.to_u64().saturating_add(symbols);
    let generic = L::Mana::try_from_u64(generic).ok_or(Full::here())?;
    Ok(L::Mana::from_printed(
        ManaCost::NONE.map_generic(|_| generic),
    ))
}

fn mana_cost(face: &Face, free: bool) -> ManaCost {
    if free {
        ManaCost::NONE
    } else if !face.has_mana_cost
        && (std::ptr::eq(face, &raw const FACE_DOWN)
            || std::ptr::eq(face, &raw const crate::card::FACE_DOWN_WARD))
    {
        // See CR 702.37c: "pay {3} rather than pay its mana cost."
        ManaCost::generic(3)
    } else {
        // CR 702.102c: "The total cost of a fused split spell includes the mana cost of
        // each half." Its combined characteristics provide that mana cost.
        face.cost
    }
}

/// The mana or alternative cost plus any chosen additional costs. Keep the option scans out of
/// the common path, which pays the mana cost directly.
#[cold]
#[inline(never)]
fn with_options(face: &Face, costs: Castings, grants: &KeyedGrants, free: bool) -> ManaCost<u64> {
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
    cost.map_generic(|_| generic)
}

/// The mana still to pay for the spell or ability being cast, once X is announced: its total
/// cost, less the generic mana objects paid for rather than mana ([`Casting::substituted`])
/// and the colored mana creatures paid for convoke ([`Casting::paid_colors`]).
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
    total_cost_with(s, t, entry, c, 0)
}

/// [`total_cost`] as it would be with `more` targets announced for a spell beyond those it
/// has, which only a strive cost reads ([`super::strive`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
pub(super) fn total_cost_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
) -> Result<PaymentCost<L>, Full> {
    let face = t.def(entry.card()).face(entry.face());
    Ok(match (entry.item, entry.ability()) {
        (StackItem::Spell { object, costs, .. }, _) => {
            let mut increase = s.cost_increase(object);
            if State::<L>::KEEPS_COMMAND_ZONE && c.from == Zone::Command {
                increase += super::commander::tax(s, object.slot);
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
            )?;
            // Cards delve exiled pay for generic mana of the locked-in total (see CR 702.66a),
            // as do creatures tapped for convoke (see CR 702.51a) and artifacts tapped for
            // improvise (see CR 702.126a), and creatures convoke tapped pay for symbols of
            // their colors.
            if cost.hybrid.has_monocolored() {
                cost = super::convoke::after_paying_monocolored::<L>(cost, c);
            } else {
                cost.generic -= L::Mana::from(c.substituted);
            }
            less_symbols_paid::<L>(&mut cost, c);
            cost
        }
        (_, Some(ability)) => {
            let a = face.ability(ability);
            let mut printed = a.cost().mana;
            if c.cost_choice().is_some() {
                printed = super::cost_choice::with_ability_choice(a.cost(), c, printed);
            }
            if t.can(Capability::AbilityCostReduction)
                && let Some(source) = entry.source().filter(|&o| s.is_current(o))
            {
                printed = super::power_up::powered_up(s, t, source.slot, a, printed);
            }
            // Increases before reductions (see CR 601.2f), as they were when the activation began.
            let more = c.activation_increase().to_u64();
            let mut cost = printed.map_generic(|n| {
                (u64::from(n).saturating_add(more))
                    .saturating_add(u64::from(printed.x).saturating_mul(entry.x.to_u64()))
            });
            if cost.phyrexian() > 0 {
                cost = super::phyrexian::paying_life(cost, c);
            }
            cost.x = 0;
            if t.can(Capability::AbilityCostReduction) {
                let source = entry.source().filter(|&o| s.is_current(o)).map(|o| o.slot);
                let reduction = c.activation_reduction.to_u64();
                cost = ability_cost::reduced(s, t, c.player, source, a, cost, reduction);
            }
            if cost.hybrid.has_monocolored() {
                cost = crate::mana::paying_generic(cost, c.substituted.into());
            } else {
                cost.generic -= u64::from(c.substituted);
            }
            let mut cost = fit_cost::<L>(cost)?;
            less_symbols_paid::<L>(&mut cost, c);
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

/// The generic mana reduction before payment (see [CR 601.2f]). See [CR 118.7a]:
/// "Effects that reduce a cost by an amount of generic mana affect only the generic mana
/// component of that cost."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
#[cold]
#[inline(never)]
fn activation_reduction<L: Layout>(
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

/// Keeps in `c`, an activation that is beginning, what its cost is raised and reduced by
/// through payment. A fixed cost can use a reduction only against the generic mana printed on it
/// and added to it. A cost with X can also use the reduction against the mana added by X.
#[cold]
#[inline(never)]
pub(super) fn lock_activation_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let player = c.player;
    let own = activation_reduction(s, t, player, slot, ability)?;
    let rules = ability_cost::reductions(s, t, player, slot, ability);
    if rules.more > 0 {
        let more = L::Count::try_from_u64(rules.more.into()).ok_or(Full::here())?;
        c.set_activation_increase(more);
    }
    let mana = rules.raised(ability.cost().mana);
    let reduction = if mana.x == 0 {
        ability_cost::fixed_reduction(mana, own, rules)
    } else {
        own.saturating_add(rules.less)
    };
    c.activation_reduction = L::Mana::try_from_u64(u64::from(reduction)).ok_or(Full::here())?;
    Ok(())
}

/// The most that reductions read from the targets
/// ([`ability_cost::aimed_reduction`]) take off `ability` of the object in `slot`, an equip
/// ability or one that reads its own target, over the objects it may target.
#[cold]
#[inline(never)]
fn best_aimed_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> u32 {
    let targets = super::targets::sole_targets(s, t, player, slot, ability);
    targets
        .sorted(|slot| slot)
        .into_iter()
        .map(|target| ability_cost::aimed_reduction(s, t, player, slot, ability, target))
        .max()
        .unwrap_or(0)
}

/// Adds to the reduction `c` keeps through payment what reductions read from the targets take
/// off the activation on top of the stack, now that its targets are chosen: the total cost
/// is found after them and then locked in (see [CR 601.2f]).
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
pub(super) fn lock_aimed_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let Some(ability) = entry.ability_in(t) else {
        return Ok(());
    };
    let Some(source) = entry.source().filter(|&o| s.is_current(o)) else {
        return Ok(());
    };
    let mut less = 0u64;
    for target in entry.targets.iter().filter_map(|x| x.as_object()) {
        less += u64::from(ability_cost::aimed_reduction(
            s,
            t,
            c.player,
            source.slot,
            ability,
            target.slot,
        ));
    }
    if less > 0 {
        let total = c.activation_reduction.to_u64().saturating_add(less);
        c.activation_reduction = L::Mana::try_from_u64(total).ok_or(Full::here())?;
    }
    Ok(())
}

/// The effective mana cost of an activation before a value for X has been chosen.
#[inline]
pub fn activation_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> Result<ManaCost, Full> {
    let mut cost = ability.cost().mana;
    if t.can(Capability::CostChoices) && ability.cost().pays_player_resources_or_chooses() {
        cost = super::cost_choice::least_ability_cost(s, t, player, slot, ability, cost);
    }
    if !t.can(Capability::AbilityCostReduction) {
        return Ok(cost);
    }
    let cost = super::power_up::powered_up(s, t, slot, ability, cost);
    let own = activation_reduction(s, t, player, slot, ability)?;
    let rules = ability_cost::reductions(s, t, player, slot, ability);
    let cost = rules.raised(cost);
    let mut reduction = ability_cost::fixed_reduction(cost, own, rules);
    // Before a target is chosen, the cost is the least that some legal target leaves.
    if ability_cost::may_be_aimed(t, ability) {
        reduction = reduction.saturating_add(best_aimed_reduction(s, t, player, slot, ability));
    }
    Ok(cost.map_generic(|n| n.saturating_sub(u8::try_from(reduction).unwrap_or(u8::MAX))))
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
        return rule_change::spell_cost(s, t, player, slot, face, 0, cost).ok();
    }
    if object.zone() != Zone::Hand {
        return None;
    }
    let player = object.owner()?;
    let face = s.copiable(slot).face(t);
    let printed = face.cost.map_generic(u64::from);
    let cost = rule_change::spell_cost(s, t, player, slot, face, 0, printed).ok()?;
    (cost != printed).then_some(cost)
}

/// What casting the exiled card in `slot` would cost `player` now under the effect that lets
/// them, when that differs from its mana cost: none when no effect lets them cast it now, and
/// none for a plotted or foretold card, which its label describes instead.
/// [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
/// cost increases, and minus all cost reductions." An airbent card's alternative cost is {2}
/// (see CR 701.65a).
#[allow(
    clippy::disallowed_methods,
    reason = "the card in exile shows the cost of its face up, the one the client draws"
)]
pub fn cost_from_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<ManaCost<u64>> {
    if s.object(slot).zone() != Zone::Exile {
        return None;
    }
    let face = s.copiable(slot).face(t);
    if !face.playable() || face.types.intersects(Types::LAND) {
        return None;
    }
    let printed = face.cost.map_generic(u64::from);
    let base = if let Some(permit) = super::start::permission(s, t, player, slot, FaceIx::FRONT) {
        let terms = permit.terms;
        if matches!(terms.status, PermitStatus::Plotted | PermitStatus::Foretold) {
            return None;
        }
        let base = if terms.waives_mana_cost() {
            ManaCost::NONE.map_generic(u64::from)
        } else {
            printed
        };
        base.map_generic(|n| n.saturating_add(u64::from(terms.generic())))
    } else {
        // The permanent that exiled the card lets it be cast for its mana cost.
        super::exiled::permission(s, t, player, slot)?;
        printed
    };
    let cost = rule_change::spell_cost(s, t, player, slot, face, 0, base).ok()?;
    (cost != printed).then_some(cost)
}

/// The chosen-object cost the caster is paying and the words it reads through.
pub fn chosen_cost_being_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(CostAction, &'static Chosen, Words)> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    let entry = top(s);
    if matches!(c.step, CastStep::Reduced) {
        let (action, chosen) = super::x_from_cost::part(entry.ability_in(t)?)?;
        return Some((action, chosen, s.entry_words(entry)));
    }
    if !matches!(c.step, CastStep::Objects(_)) {
        return None;
    }
    if !super::parts::pays_with_objects(t, entry, c) {
        return None;
    }
    let (action, chosen) = super::parts::part_being_paid(t, entry, c);
    Some((action, chosen, s.entry_words(entry)))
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
        super::parts::chosen_among(t, entry, c)?,
        s.entry_words(entry),
    ))
}

/// Whether the caster is choosing the permanent for the spell's emerge cost, the creature for
/// its harmonize cost (see CR 702.180b), or a permanent to sacrifice for a lower cost. See CR 702.119c, "You choose which
/// permanent to sacrifice as you choose to pay a spell's emerge cost (see rule 601.2b), and you
/// sacrifice that permanent as you pay the total cost (see rule 601.2h)."
pub fn choosing_emerge_sacrifice<L: Layout>(s: &State<L>) -> bool {
    matches!(s.pending(), Pending::Casting(c)
        if matches!(c.step, CastStep::Reduced) && c.kind != CastKind::Activation)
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
        Pending::Casting(c) => total_cost(
            s,
            t,
            &StackEntry {
                x,
                ..top(s).clone()
            },
            &c,
        )
        .ok(),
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
        | Pending::TurningFaceUp { .. }
        | Pending::OrderEntered { .. }
        | Pending::EnterChoosing { .. }
        | Pending::EnterPaying { .. }
        | Pending::ManaAction(_)
        | Pending::ManaColor { .. }
        | Pending::Outlet { .. }
        | Pending::ManaType(_)
        | Pending::ManaPrice { .. }
        | Pending::Companion { .. }
        | Pending::CompanionPayment { .. }
        | Pending::UnlockingDoor { .. }
        | Pending::PayingToAttack { .. }
        | Pending::ArrangePiles { .. }
        | Pending::CommandZone { .. }
        | Pending::Exert { .. }
        | Pending::Enlist { .. }
        | Pending::KeepTapped { .. }
        | Pending::LimitUntap { .. }
        | Pending::ReplaceDestruction { .. }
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
    Payability::of(s, t, entry)
        .covers(s, t, c, entry, cost)
        .unwrap_or(true)
}

/// `spent` with the permanent an "Exile [the granter]" or "Tap [the granter]" cost of `ability`
/// takes, which is kept
/// from the mana payment ([CR 118.3]): "A player can't pay a cost without having the necessary
/// resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn keep_granter<L: Layout>(
    entry: &StackEntry<L>,
    ability: &Ability,
    mut spent: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if ability.cost().takes_granter()
        && let StackItem::Activated {
            paid: Some(granter),
            ..
        } = entry.item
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
            let spent = spent_by_cost(source, ability);
            if t.can(Capability::ReadsGranter) {
                keep_granter(entry, ability, spent)
            } else {
                spent
            }
        }
        None if t.can(Capability::UsesPermanentToCast) => super::reduced::kept(s, t, entry),
        None => Bitboard::EMPTY,
    }
}
