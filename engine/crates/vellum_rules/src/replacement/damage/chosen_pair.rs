//! Damage between the two players that a permanent chose as it entered
//! ([`vellum_card::DamageMatch::BETWEEN_CHOSEN_PLAYERS`]).
//!
//! Implements: none. The parent module declares the rules of damage replacement.

use super::{Damage, Recipient};
use crate::layout::Layout;
use crate::state::State;

/// Whether `p` is damage from a source that one of the two players chosen for the permanent in
/// `slot` controls to the other of them, or to a permanent that the other controls. A source that
/// has left is controlled by whoever last controlled it (see [CR 608.2h]), and one that never had a
/// controller by its owner (see [CR 108.4a]). A chosen player who has left the game is neither of
/// the two.
///
/// [CR 108.4a]: https://yawgatog.com/resources/magic-rules/#R1084a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn accepts<L: Layout>(s: &State<L>, slot: L::Slot, p: &Damage<L>) -> bool {
    let two = s.two_players_chosen_by(s.object_ref(slot));
    let departed = (!s.is_current(p.source))
        .then(|| s.last_known(p.source))
        .flatten();
    let dealer = match departed {
        Some(row) => Some(row.derived.controller),
        None => s.controller_or_owner(p.source.slot),
    };
    let dealt_to = match p.to {
        Recipient::Player(player) => Some(player),
        Recipient::Permanent(object) if s.is_current(object) => Some(s.controller(object.slot)),
        Recipient::Permanent(_) => None,
    };
    dealer.zip(dealt_to).is_some_and(|(dealer, other)| {
        dealer != other && two.contains(dealer) && two.contains(other)
    })
}
