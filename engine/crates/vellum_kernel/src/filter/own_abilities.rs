//! Whether an object has unearth ([`Filter::HasUnearth`](vellum_card::Filter::HasUnearth)) or level
//! up ([`Filter::HasLevelUp`](vellum_card::Filter::HasLevelUp)) among the abilities it has now.
//!
//! Implements: none. Both are activated abilities, which `vellum_rules` activates (see CR 602.2).

use vellum_card::{Ability, Face};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the object in `slot` has an ability that `is` accepts: a permanent's after the layers, a
/// card's with those effects give it where it is. A card exiled face down has none (see CR 406.3a).
/// Out of line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
fn has<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, is: fn(&Ability) -> bool) -> bool {
    let object = s.object(slot);
    (object.on_battlefield() || !object.face().is_face_down())
        && (s.abilities(t, slot).any(|(_, a)| is(a))
            || (s.card_grants(t, slot)).any(|given| is(given.ability(t))))
}

fn is_unearth(ability: &Ability) -> bool {
    ability.unearth_exile_index().is_some()
}

pub(super) fn has_unearth<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, is_unearth)
}

/// See [CR 702.87a]: "“Level up [cost]” means “[Cost]: Put a level counter on this permanent.
/// Activate only as a sorcery.”" The level symbols of a leveler are other abilities, so a creature
/// given one of those alone has no level up.
///
/// [CR 702.87a]: https://yawgatog.com/resources/magic-rules/#R70287a
pub(super) fn has_level_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, Ability::is_level_up)
}

/// Whether `face` prints an unearth ability.
pub(super) fn prints_unearth(face: &Face) -> bool {
    face.abilities.iter().any(is_unearth)
}

/// Whether `face` prints a level up ability.
pub fn prints_level_up(face: &Face) -> bool {
    face.abilities.iter().any(Ability::is_level_up)
}
