//! An activated ability whose mana the game works out: its card's own mana cost
//! ([`CostPart::ItsManaCost`]), "The embalm cost is equal to its mana cost", or generic mana for an
//! amount ([`CostPart::GenericMana`]), "X is the mana value of the exiled card", or the mana cost of
//! a card that the cost exiles ([`CostPart::PaidCardManaCost`]).
//!
//! A card's mana cost is read of the card wherever a printed cost's would be, so its colored, hybrid and
//! Phyrexian symbols are chosen and paid as those of any other activation. An {X} of it is 0
//! ([`of_card`]).
//!
//! Implements: none. Gives the ability's mana to the total cost (CR 601.2f).
//!
//! [`CostPart::ItsManaCost`]: vellum_card::CostPart::ItsManaCost
//! [`CostPart::GenericMana`]: vellum_card::CostPart::GenericMana
//! [`CostPart::PaidCardManaCost`]: vellum_card::CostPart::PaidCardManaCost

use crate::card::{Ability, Amount, ManaCost, Objects};
use crate::casting::chosen_opponent;
use crate::ids::Seat;
use crate::interpret::amount_of_source;
use crate::layout::Layout;
use crate::state::{ObjectRef, StackEntry, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;

/// The mana of `ability`'s cost before anything raises or reduces it, where `source` is the object
/// with the ability and `player` activates it: the printed cost, with the generic mana that its
/// amounts come to, or the object's mana cost where the cost says so. One test in a game whose
/// effects give no card an ability and whose abilities cost no mana for an amount. The slot of
/// `source` still holds the card once the cost has exiled it.
#[inline]
pub(crate) fn of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: Option<ObjectRef<L>>,
    ability: &Ability,
) -> ManaCost {
    if t.can(Capability::GivesCardAbilities) {
        found(s, t, player, source, ability)
    } else {
        ability.cost().mana
    }
}

/// [`of`] for the ability `entry` on the stack, of which `ability` is the definition: with the mana
/// cost of the card its cost exiles once that card is chosen.
#[inline]
pub(crate) fn of_entry<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
) -> ManaCost {
    if t.can(Capability::GivesCardAbilities)
        && ability.cost().is_paid_card_mana_cost()
        && let Some(card) = entry.paid()
    {
        return of_card(s, t, card.slot);
    }
    if t.can(Capability::GivesCardAbilities)
        && ability.cost().mana_cost_of().is_some()
        && let Some(host) = entry.paid()
    {
        return of_named(s, t, host);
    }
    // The number for the opponent chosen, once one is.
    if chosen_opponent::is_named_by(t, ability) {
        let more = u8::try_from(entry.x.to_u64()).unwrap_or(u8::MAX);
        return ability.cost().mana.map_generic(|n| n.saturating_add(more));
    }
    of(s, t, entry.controller(), entry.source(), ability)
}

/// The mana cost of the card in `slot`, in a graveyard or exiled from there for a cost, that a
/// player pays without casting it, for an ability of that card or of another. See [CR 107.3g]: "If
/// a card in any zone other than the stack has an {X} in its mana cost, the value of {X} is treated
/// as 0".
///
/// [CR 107.3g]: https://yawgatog.com/resources/magic-rules/#R1073g
pub(crate) fn of_card<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> ManaCost {
    s.copiable(slot).mana_cost(t).with_x(0)
}

/// The mana cost of the object in `slot`, which a resolving effect has a player pay (see
/// CR 118.12), or none where it has no mana cost and so can't be paid ([`has_none`]).
#[cold]
#[inline(never)]
pub(super) fn to_pay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<ManaCost> {
    (!has_none(s, t, slot)).then(|| of_card(s, t, slot))
}

/// The mana cost of the spell in `slot`, whose {X} is `x`, for a player to pay (see CR 118.12),
/// or none where it has no mana cost.
#[cold]
#[inline(never)]
pub(super) fn of_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    x: u64,
) -> Option<ManaCost> {
    (!has_none(s, t, slot)).then(|| s.copiable(slot).mana_cost(t).with_x(x))
}

/// [`of`] in a game that has such an ability. The amounts are read for `source` as it was when the
/// ability was activated, though it has left since, so that a cost which is partly paid stays as it
/// is (see CR 601.2f). An amount this layout can't hold is more than 255, the most mana a cost asks
/// for.
#[cold]
#[inline(never)]
fn found<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: Option<ObjectRef<L>>,
    ability: &Ability,
) -> ManaCost {
    let cost = ability.cost();
    let Some(source) = source else {
        return cost.mana;
    };
    if cost.is_its_mana_cost() {
        return of_card(s, t, source.slot);
    }
    if cost.mana_cost_of().is_some() {
        return host(s, source.slot).map_or(cost.mana, |host| of_card(s, t, host));
    }
    if cost.names_chosen_opponent() {
        let least = chosen_opponent::least(s, t, player, source.slot, ability);
        let more = least.unwrap_or(u8::MAX);
        return cost.mana.map_generic(|n| n.saturating_add(more));
    }
    // What reads the target is found once the target is chosen, as an increase
    // ([`crate::continuous::ability_cost::aimed_increase`]).
    let aimed = |amount: &Amount| cost.aimed_amounts().any(|aimed| aimed == amount);
    let known = cost.generic_amounts().filter(|amount| !aimed(amount));
    let more = known.fold(0u8, |more, &amount| {
        let n = amount_of_source(s, t, source, player, amount).unwrap_or(u32::MAX);
        more.saturating_add(u8::try_from(n).unwrap_or(u8::MAX))
    });
    cost.mana.map_generic(|n| n.saturating_add(more))
}

/// The creature that the permanent in `slot` is attached to, whose mana cost a
/// [`vellum_card::CostPart::ManaCostOf`] asks for. The card table admits no other object there.
fn host<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<L::Slot> {
    s.object(slot).attached_to()
}

/// The object whose mana cost `ability`, of the object in `slot`, asks for, which its stack entry
/// keeps. A mana ability may move that creature while the cost is being paid, and the total cost was
/// settled before that ([CR 601.2f]): "Then the resulting total cost becomes “locked in.”"
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[inline]
pub(super) fn named<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> Option<ObjectRef<L>> {
    if !t.can(Capability::GivesCardAbilities) || ability.cost().mana_cost_of().is_none() {
        return None;
    }
    host(s, slot).map(|host| s.object_ref(host))
}

/// The mana cost of `object` ([`of_card`]), or the one it last had if it has left (see
/// CR 608.2h).
#[cold]
#[inline(never)]
fn of_named<L: Layout>(s: &State<L>, t: &GameTable, object: ObjectRef<L>) -> ManaCost {
    if !s.is_current(object)
        && let Some(row) = s.last_known(object)
    {
        return row.copiable.mana_cost(t).with_x(0);
    }
    of_card(s, t, object.slot)
}

/// Whether the object in `slot` has no mana cost (see [CR 118.6]): "Some objects have
/// no mana cost. This represents an unpayable cost." A copy made without one, as embalm's token
/// is, has none either.
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "whether the card has a mana cost at all is its face up's"
)]
pub(super) fn has_none<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !s.definition(slot).face(t).has_mana_cost || s.copiable(slot).lacks_mana_cost(t)
}

/// Whether the cost can't be paid whatever mana there is: it is the mana cost of the object with the
/// ability or of the creature that is attached to, and that has none ([`has_none`]), or its generic mana is the mana value of the card exiled
/// with that object, and none is, or a number of an opponent, and `player` has none. That X is undefined, not 0. A card in exile
/// whose mana value is 0 makes a cost of {0}, which can be paid.
#[inline]
pub(super) fn unpayable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    t.can(Capability::GivesCardAbilities)
        && (ability.cost().is_its_mana_cost() && has_none(s, t, slot)
            || ability.cost().mana_cost_of().is_some()
                && host(s, slot).is_none_or(|host| has_none(s, t, host))
            || s.opponents_of(player).is_empty() && ability.cost().names_chosen_opponent()
            || costs_missing_card(s, t, slot, ability))
}

/// Whether `ability` costs the mana value of the card exiled with its source, in `slot`, while no
/// card is (see [CR 607.2a]): "The second ability refers only to cards in the exile zone that were
/// put there as a result of an instruction to exile them in the first ability."
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
fn costs_missing_card<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    (ability.cost().generic_amounts())
        .any(|amount| matches!(amount, Amount::ManaValue(Objects::ExiledWithThis)))
        && s.exiled_with_count(
            t,
            s.object_ref(slot),
            vellum_kernel::query::ExiledCards::Every,
        ) == 0
}
