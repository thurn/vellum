//! What an Aura card in a graveyard was attached to, for "return any number of Aura cards that were
//! attached to it from your graveyard" ([`vellum_card::Filter::AttachedTo`] of the object an
//! ability triggered on).
//!
//! Implements: none. The interpreter's scene declares the rule about finding such a card.

use vellum_kernel::memos::Link;

use super::PreparedMove;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Memo, State, Zone};

/// The permanent that the one in `slot`, about to move from `from` to `dest`, was attached to as
/// that permanent left the battlefield, earlier or as one of `moves`, if the card is to remember it in the graveyard. See
/// [CR 400.7f], which finds "the new object that each Aura enchanting it became in its owner's
/// graveyard as a result of being put there as a state-based action for not being attached to a
/// permanent"; an Aura that leaves together with its host is found the same way. One that has since
/// become attached to something else was not put there because that host left. A token is no card,
/// and ceases to exist there (see CR 111.7).
///
/// [CR 400.7f]: https://yawgatog.com/resources/magic-rules/#R4007f
#[cold]
#[inline(never)]
pub(super) fn to_keep<L: Layout>(
    s: &State<L>,
    moves: &[PreparedMove<L>],
    slot: L::Slot,
    from: Zone,
    dest: Zone,
) -> Option<Link<L>> {
    let object = s.object(slot);
    if (from, dest) != (Zone::Battlefield, Zone::Graveyard) || object.is_token() {
        return None;
    }
    // A host that phased out and in again is remembered too, though it never left.
    let left = |host: &Link<L>| {
        !host.is(s.object_ref(host.slot)) || moves.iter().any(|&(moved, ..)| moved == host.slot)
    };
    (s.former_host(slot))
        .filter(|host| object.attached_to().is_none_or(|on| on == host.slot))
        .filter(left)
}

/// Has the card in `slot`, now in a graveyard, remember `host`.
#[cold]
#[inline(never)]
pub(super) fn keep<L: Layout>(s: &mut State<L>, slot: L::Slot, host: Link<L>) -> Result<(), Full> {
    s.remember(slot, Memo::WasAttachedTo(host))
}
