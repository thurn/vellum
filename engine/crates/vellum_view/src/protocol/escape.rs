//! Whether a card has escape, which MTG Arena marks with a broken chain at the card's top-left corner:
//! on the card in hand (`G-0349Izc0U` 4:58, Kroxa), on a card in a graveyard, whether its escape
//! is printed or Underworld Breach grants it (`wF9V0THz2Ms` 14:33), and on the spell on the stack
//! whichever way it was cast (`4NAmeM3Eoj4` 25:08, an Uro that is then sacrificed).

use vellum_engine::{GameTable, Layout, Observation, Zone};

/// Whether the card in `slot` has escape ([`super::ObjectView::escape`]). A graveyard and the
/// stack are public, so both players see it there, while a card in hand tells only its owner.
///
/// A spell has only the escape its own face lists: Underworld Breach grants it to "each nonland
/// card in your graveyard", and the spell has left the graveyard.
pub(super) fn of<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let object = obs.object(slot);
    let shown = match object.zone() {
        Zone::Hand => object.owner() == Some(obs.viewer()),
        Zone::Graveyard => true,
        Zone::Stack => obs.knows(slot) && !object.face().is_face_down(),
        _ => false,
    };
    shown && obs.shown().has_escape(t, slot)
}
