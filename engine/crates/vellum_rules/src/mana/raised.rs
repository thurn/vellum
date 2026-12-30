//! Mana abilities at priority whose cost a static ability raises, as "Activated abilities of
//! sources with the chosen name cost {2} more to activate." does: one with no mana in its cost
//! then has a price, which is paid before the rest of its cost. An outlet whose own cost has mana,
//! as "{B}, {T}, Discard a card: Add {B}{B}{B}." has, is offered in the same way.
//!
//! Whether one whose cost takes life, energy or counters can be activated now is asked here too.
//!
//! Implements: none. Offers the activations of CR 605.3, which `mana::priority` carries out.

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, CostAction, ObjectAbility};
use crate::casting::added_part::Owed;
use crate::continuous::ability_cost::{Begins, is_raised, reduced_mana_at};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::table::{
    Capability, GameTable, announces_x, counted_removal, has_price, is_energy_price,
    is_exert_price, is_life_price, is_outlet_mana, put_counter, removed_counter,
};

use super::limits::used_up;
use super::outlet::{can_pay, ways};
use super::pool::{Funds, FundsCell};
use super::sources::{allowed, can_tap, can_untap};

/// Whether the outlet `a` of the permanent in `slot` has mana in its cost, printed there or added by
/// a static ability: `player` pays it first, at priority, and no payment activates it.
#[inline]
pub(super) fn outlet_has_price<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    has_price(a) || is_raised(s, t, player, slot, a)
}

/// Whether `ability` of the permanent in `slot`, `a`, is a mana ability whose cost is raised, or an
/// outlet with a price ([`outlet_has_price`]), that
/// `player` can activate now: the source can pay what the ability's cost asks of it, there are
/// permanents for a cost that takes others, and their funds pay the price.
#[cold]
#[inline(never)]
pub(super) fn can_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    funds: &FundsCell<L>,
) -> bool {
    let d = s.derived(slot);
    a.kind() == AbilityKind::Mana
        && (is_raised(s, t, player, slot, a) || (has_price(a) && is_outlet_mana(a)))
        && (!a.cost().does(CostAction::Tap) || can_tap(s, t, player, slot, d))
        && (!a.cost().untaps() || can_untap(s, t, player, slot, d))
        && super::counted::source_pays(s, t, player, slot, a)
        && can_pay_rest(s, t, player, slot, (ability, a), funds)
}

/// Whether `player` may activate `ability` of the permanent in `slot`, a mana ability `a`, and can
/// pay what its cost asks besides tapping or untapping the permanent: mana, life, energy, counters on
/// the permanent and other objects.
pub(super) fn can_pay_rest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    funds: &FundsCell<L>,
) -> bool {
    if (a.cost().mana.x != 0 && !announces_x(a))
        || removed_counter(a).is_some_and(|(kind, n)| s.counters_of(slot, kind) < n.into())
        || put_counter(a).is_some_and(|(kind, _)| {
            crate::continuous::rule_change::permanent_cant_get_counters(s, t, slot, kind)
        })
        || !super::toll::can_pay(s, t, player, slot, a)
        || !allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        || used_up(s, t, slot, ability, a)
        || is_outlet_mana(a) && !can_pay(s, t, player, slot, ability, a)
    {
        return false;
    }
    if Owed::of(s, t, player, slot, a).is_some_and(|owed| !owed.payable(s, t)) {
        return false;
    }
    let price = reduced_mana_at(s, t, player, slot, a, 0, Begins::Now);
    if price.is_zero() {
        return true;
    }
    let exclude = kept_from_price(s, t, player, slot, ability, a);
    (funds.get_or_init(|| Funds::of(s, t, player)).as_ref())
        .is_ok_and(|f| super::price::pays(s, t, f, player, price, exclude, (slot, ability, a)))
}

/// Offers each mana ability of the permanent in `slot` whose cost is raised and which `player` can
/// activate now, but for those priority offers apart from tapping ahead: an outlet and one
/// activated only as an instant.
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    funds: &FundsCell<L>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    for (ability, a) in s.abilities(t, slot) {
        if !a.timing().needs_priority()
            && !is_outlet_mana(a)
            && can_activate(s, t, player, slot, (ability, a), funds)
        {
            out.push(Opt::Activate { slot, ability })?;
        }
    }
    Ok(())
}

/// Whether `a` of the permanent in `slot` is a mana ability whose cost is raised. An activated
/// ability of any other kind has the casting steps to pay its price.
pub(super) fn is_raised_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    a.kind() == AbilityKind::Mana
        && (s.controller_or_owner(slot)).is_some_and(|player| is_raised(s, t, player, slot, a))
}

/// The permanents whose mana may not pay the price of `ability` of the permanent in `slot`: the
/// source, and where the rest of the cost takes other permanents, those that paying the price
/// could use up. Tapping one for mana leaves it for a cost that sacrifices it, but not for one
/// that taps it, and one sacrificed for its mana is left for neither. A card of the hand that makes
/// mana there is exiled for it.
pub(super) fn kept_from_price<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Bitboard<L::Slot> {
    let itself = Bitboard::single(slot);
    if !is_outlet_mana(a) {
        return itself;
    }
    // The price takes no card of a graveyard, so a cost that can exile some always keeps enough.
    let mut kept = Bitboard::EMPTY;
    for way in ways(s, t, player, slot, ability, a, Bitboard::EMPTY) {
        let used_up = way.able.filter(|other| {
            way.action == CostAction::Tap
                || (t.can(Capability::HandMana)
                    && super::hand::makes(s, t, player, other).is_some())
                || (super::outlet::removes_a_permanent(way.action, &way.chosen)
                    && (s.definition(other).facts(t).has_mana_beyond_tap()
                        || super::sources::is_granted_alternative(s, t, other)))
        });
        if used_up.is_empty() {
            return itself;
        }
        kept |= used_up;
    }
    itself | kept
}

/// Whether `ability` of the permanent in `slot`, `a`, is a mana ability whose whole cost is
/// paying life, with an optional {T} ([`is_life_price`]), or energy with {T}
/// ([`is_energy_price`]), or exerting the source with {T} ([`is_exert_price`]), that `player` can
/// activate now: they have the life (see CR 119.4) or the energy (see CR 118.3), and the source
/// can be tapped if the cost says {T}. Its mana may be restricted: the pool keeps the restriction.
pub(super) fn is_toll_mana_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    (is_life_price(a) || is_energy_price(a) || is_exert_price(a))
        && s.controller(slot) == player
        && super::toll::can_pay(s, t, player, slot, a)
        && !a.timing().needs_priority()
        && !is_raised(s, t, player, slot, a)
        && (!a.cost().does(CostAction::Tap) || can_tap(s, t, player, slot, s.derived(slot)))
        && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        && !used_up(s, t, slot, ability, a)
}

/// Whether `ability` of the permanent in `slot`, `a`, is a mana ability whose cost removes
/// counters from its source ([`removed_counter`]) that `player` can activate now: the source
/// has as many of the kind (see CR 118.3), can be tapped if the cost says {T}, and the ability's mana is
/// unrestricted. Or one that removes as many as its controller says, with no mana in its cost
/// ([`counted_removal`]), whose mana may be restricted.
pub(super) fn is_counter_mana_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    let counted = counted_removal(a).is_some() && a.cost().mana.is_zero();
    let puts = put_counter(a).is_some_and(|(kind, _)| {
        !crate::continuous::rule_change::permanent_cant_get_counters(s, t, slot, kind)
    });
    (counted
        || puts
        || removed_counter(a).is_some_and(|(kind, n)| s.counters_of(slot, kind) >= n.into()))
        && super::counted::source_pays(s, t, player, slot, a)
        && !a.timing().needs_priority()
        && (counted || a.spend().is_none())
        && !is_raised(s, t, player, slot, a)
        && (!a.cost().does(CostAction::Tap) || can_tap(s, t, player, slot, s.derived(slot)))
        && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        && !used_up(s, t, slot, ability, a)
}

/// Puts the counters `puts` says, if any, on `source` as a mana ability's cost
/// ([`crate::table::put_counter`]), paid before the ability adds its mana (see CR 605.3b).
pub(super) fn put_cost_counter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut crate::replacement::event::Sink<L>,
    source: crate::state::ObjectRef<L>,
    player: Seat,
    puts: Option<(vellum_card::CounterKind, u8)>,
) -> Result<(), Full> {
    let Some((kind, n)) = puts else {
        return Ok(());
    };
    let Some(permanent) = s.permanent(source) else {
        return Ok(());
    };
    let by = crate::zones::counters::Putter::other(player);
    crate::zones::counters::add(
        &mut crate::game::Game::new(s, t, sink),
        permanent,
        kind,
        n.into(),
        by,
    )
}
