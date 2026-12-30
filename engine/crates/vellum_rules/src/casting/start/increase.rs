//! The permission that has a card cost more to cast, or gives the spell affinity.
//!
//! Implements: none. Reads the permissions its parent module grants.

use vellum_card::{Face, PermitStatus};

use super::permission;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Permitted, State};
use crate::table::GameTable;

/// The card whose permission has `player` pay more to cast `face` of the card in `slot`, still where
/// it is, if one does ([`vellum_kernel::state::Permission::increase`]). Out of line: only a cast that
/// an increase applies to comes here, in a game where a target changes what a spell costs.
#[cold]
#[inline(never)]
pub(crate) fn increased_by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<L::Card> {
    permission_for(s, t, player, slot, face)
        .filter(|p| p.terms.increase > 0)
        .map(|p| p.source)
}

/// The card whose permission gives affinity to the spell that `player` would cast `face` of the card
/// in `slot` as, still where it is, if one does ([`PermitStatus::WithAffinity`]). No face is read
/// unless the card has such a permission.
#[inline]
pub(crate) fn affinity_by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<L::Card> {
    let gives = |p: &Permitted<L>| p.terms.status == PermitStatus::WithAffinity;
    if !s
        .cast_permissions()
        .any(|p| p.card.slot == slot && gives(&p))
    {
        return None;
    }
    permission_for(s, t, player, slot, face)
        .filter(gives)
        .map(|p| p.source)
}

/// The permission under which `player` would cast `face` of the card in `slot`, if one lets them.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
fn permission_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<Permitted<L>> {
    let ix = (s.card_def(t, slot)?.face_ixs())
        .find(|&ix| std::ptr::eq(s.copiable(slot).turned(t, ix).face(t), face))?;
    permission(s, t, player, slot, ix)
}
