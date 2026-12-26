//! The permission that has a card cost more to cast.
//!
//! Implements: none. Reads the permissions its parent module grants.

use vellum_card::Face;

use super::permission;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The card whose permission has `player` pay more to cast `face` of the card in `slot`, still where
/// it is, if one does ([`vellum_kernel::state::Permission::increase`]). Out of line: only a cast that
/// an increase applies to comes here, in a game where a target changes what a spell costs.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
pub(crate) fn increased_by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<L::Card> {
    let ix = (s.card_def(t, slot)?.face_ixs())
        .find(|&ix| std::ptr::eq(s.copiable(slot).turned(t, ix).face(t), face))?;
    permission(s, t, player, slot, ix)
        .filter(|p| p.terms.increase > 0)
        .map(|p| p.source)
}
