//! Exiling a resolving Adventure and recording who may play its card.
//!
//! Implements: CR 716.3c, CR 716.3d

use vellum_kernel::reference::Spell;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{Reason, Sink};
use crate::state::{
    Continuous, Duration, FacesPermitted, Free, Permission, SpendAs, StackEntry, State, Zone,
};
use crate::table::GameTable;

use super::leave_stack;

/// Finishes a successfully resolved Adventure ([CR 716.3d]): "Instead of putting a spell that
/// was cast as an Adventure into its owner’s graveyard as it resolves, its controller exiles
/// it." The permission is keyed to the card's new incarnation: "For as long as that card
/// remains exiled, that player may play it." A land card with an Adventure is played as a land,
/// since a land is never cast (see [CR 305.9]): "It can't be cast as a spell." A copy counts as cast as an Adventure
/// ([CR 716.3c]): "Any rule or effect that refers to a spell cast as an Adventure refers to
/// the copy as well." The copy has no card to play. It ceases to exist in exile as a state-based action
/// (see CR 704.5e).
///
/// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
/// [CR 716.3c]: https://yawgatog.com/resources/magic-rules/#R7163c
/// [CR 716.3d]: https://yawgatog.com/resources/magic-rules/#R7163d
pub(super) fn finish_adventure<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
) -> Result<(), Full> {
    let slot = spell.slot();
    let copy = s.object(slot).is_token();
    leave_stack(s, t, sink, entry, Zone::Exile, Reason::Resolve)?;
    if copy || s.object(slot).zone() != Zone::Exile {
        return Ok(());
    }
    let land = crate::engine::land_face(s, t, slot).is_some();
    let permission = Permission {
        player: entry.controller(),
        increase: 0,
        faces: FacesPermitted::NotAdventure,
        unavailable_on_turn: None,
        free: Free::No,
        instead: None,
        during_your_turn: false,
        plays_land: land,
        lands_tapped: false,
        spends: SpendAs::Itself,
        status: vellum_card::PermitStatus::None,
        replacement: None,
    };
    let card = s.object_ref(slot);
    s.start_effect(
        entry.card(),
        Continuous::Cast(card, permission),
        Duration::Indefinite,
    )
}
