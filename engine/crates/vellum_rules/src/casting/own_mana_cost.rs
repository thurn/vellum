//! An activated ability whose mana the game works out: its card's own mana cost
//! ([`CostPart::ItsManaCost`]), "The embalm cost is equal to its mana cost", or generic mana for an
//! amount ([`CostPart::GenericMana`]), "X is the mana value of the exiled card".
//!
//! A card's mana cost is read of the card wherever a printed cost's would be, so its colored, hybrid and
//! Phyrexian symbols and its {X} are chosen and paid as those of any other activation.
//!
//! Implements: none. Gives the ability's mana to the total cost (CR 601.2f).
//!
//! [`CostPart::ItsManaCost`]: vellum_card::CostPart::ItsManaCost
//! [`CostPart::GenericMana`]: vellum_card::CostPart::GenericMana

use crate::card::{Ability, ManaCost};
use crate::ids::Seat;
use crate::interpret::amount_of_source;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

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
        return s.copiable(source.slot).mana_cost(t);
    }
    let more = cost.generic_amounts().fold(0u8, |more, &amount| {
        let n = amount_of_source(s, t, source, player, amount).unwrap_or(u32::MAX);
        more.saturating_add(u8::try_from(n).unwrap_or(u8::MAX))
    });
    cost.mana.map_generic(|n| n.saturating_add(more))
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
