//! An activated ability whose cost is its card's own mana cost ([`CostPart::ItsManaCost`]): "The
//! embalm cost is equal to its mana cost."
//!
//! The mana is read of the card wherever a printed cost's would be, so its colored, hybrid and
//! Phyrexian symbols and its {X} are chosen and paid as those of any other activation.
//!
//! Implements: none. Gives the ability's mana to the total cost (CR 601.2f).
//!
//! [`CostPart::ItsManaCost`]: vellum_card::CostPart::ItsManaCost

use crate::card::{Ability, ManaCost};
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The mana of `ability`'s cost before anything raises or reduces it, where `slot` holds the
/// object with the ability: the printed cost, or the object's mana cost where the cost says so.
/// One test in a game whose effects give no card an ability. The slot still holds the card once
/// the cost has exiled it.
#[inline]
pub(crate) fn of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: Option<L::Slot>,
    ability: &Ability,
) -> ManaCost {
    if t.can(Capability::GivesCardAbilities) {
        found(s, t, slot, ability)
    } else {
        ability.cost().mana
    }
}

/// [`of`] in a game whose effects give cards abilities.
#[cold]
#[inline(never)]
fn found<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: Option<L::Slot>,
    ability: &Ability,
) -> ManaCost {
    let printed = ability.cost().mana;
    match slot {
        Some(slot) if ability.cost().is_its_mana_cost() => s.copiable(slot).mana_cost(t),
        _ => printed,
    }
}

/// Whether the cost is the mana cost of an object with none (see [CR 118.6]): "Some objects have
/// no mana cost. This represents an unpayable cost."
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "whether the card has a mana cost at all is its face up's"
)]
pub(super) fn unpayable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    t.can(Capability::GivesCardAbilities)
        && ability.cost().is_its_mana_cost()
        && !s.definition(slot).face(t).has_mana_cost
}
