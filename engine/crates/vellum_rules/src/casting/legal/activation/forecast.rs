//! Whether a player can activate a forecast ability of a card in their hand, which makes their
//! upkeep a stop ([`crate::turn::stops`]).
//!
//! Implements: none. Asks the checks of CR 602.5 about the forecast abilities in one hand.

use crate::card::{FaceAbility, ObjectAbility};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

use super::super::Situation;
use super::{activatable, prohibited};

/// Whether `player` can activate a forecast ability now (see [CR 702.57b]): "A forecast ability
/// may be activated only during the upkeep step of the card's owner and only once each turn." A
/// mana search too large for the layout counts as one they can activate, since the question then
/// settles it.
///
/// [CR 702.57b]: https://yawgatog.com/resources/magic-rules/#R70257b
#[allow(
    clippy::disallowed_methods,
    reason = "reads each own activated ability by its index from `FaceFacts::activated`"
)]
#[cold]
#[inline(never)]
pub(crate) fn can_forecast<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let now = Situation::<L>::of(player);
    let found = s.zone(ZoneKey::Of(player, Zone::Hand)).any(|slot| {
        let def = s.definition(slot);
        let face = def.face(t);
        let lost = !s.has_every_ability(slot);
        def.facts(t).activated().any(|i| {
            let ability = ObjectAbility::Own(i);
            face.ability(FaceAbility::Own(i)).is_forecast()
                && (!lost || s.has(t, slot, ability))
                && !prohibited(s, t, player, slot)
                && activatable(s, t, &now, slot, ability)
        })
    });
    found || now.complete().is_err()
}
