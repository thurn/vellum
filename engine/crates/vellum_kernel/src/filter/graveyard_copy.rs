//! Whether an object has embalm ([`Filter::HasEmbalm`](vellum_card::Filter::HasEmbalm)) or eternalize
//! ([`Filter::HasEternalize`](vellum_card::Filter::HasEternalize)).
//!
//! Implements: none. The abilities themselves are activated in `vellum_rules` (see CR 702.128 and
//! CR 702.129).

use vellum_card::{Face, GraveyardCopy};

use super::combined::has_casting_ability;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the object in `slot` has the ability `copy` names among those it has now: one that its
/// face prints and it has not lost, or one that an effect gives it as a card. A card that is face
/// down has none (see CR 406.3a and CR 708.2a). Out of line: only a game with a card that asks
/// comes here.
#[cold]
#[inline(never)]
pub(super) fn has<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    copy: GraveyardCopy,
) -> bool {
    let prints = match copy {
        GraveyardCopy::Embalm => Face::has_embalm,
        GraveyardCopy::Eternalize => Face::has_eternalize,
    };
    has_casting_ability(s, t, slot, prints)
        || !s.object(slot).face().is_face_down()
            && s.card_grants(t, slot).any(|given| {
                // The exception that tells the two apart is on the face that gives the ability.
                let face = t.def(given.card).face(given.printed(t).0);
                given.ability(t).graveyard_copy(face) == Some(copy)
            })
}
