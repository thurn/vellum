//! Whether an object has a cycling ability ([`Filter::HasCycling`](vellum_card::Filter::HasCycling)).
//!
//! Implements: none. Cycling itself is in `vellum_rules` (see CR 702.29).

use vellum_card::{Ability, Face};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the object in `slot` has a cycling ability among those it has now: a permanent's after
/// the layers, and a card's with those that effects give it where it is. A card exiled face down
/// has none (see CR 406.3a). Out of line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
pub(super) fn has_cycling<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let object = s.object(slot);
    (object.on_battlefield() || !object.face().is_face_down())
        && (has_own_cycling(s, t, slot)
            || (s.card_grants(t, slot)).any(|given| given.ability(t).is_cycling()))
}

/// Whether the object in `slot` has a cycling ability without those that effects give a card that is
/// no permanent: for a card in a graveyard or in exile, one it prints. The layers ask this while
/// they are being computed, when what static abilities give such cards can't be read yet.
pub(crate) fn has_own_cycling<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot).any(|(_, a)| a.is_cycling())
}

/// Whether `face` prints a cycling ability.
pub fn prints_cycling(face: &Face) -> bool {
    face.abilities.iter().any(Ability::is_cycling)
}
