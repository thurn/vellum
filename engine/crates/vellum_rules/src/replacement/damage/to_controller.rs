//! "All damage that would be dealt to enchanted creature is dealt to its controller instead."
//! ([`vellum_card::Rewrite::DealtToItsController`]): a redirection (see [CR 614.9]) of a static ability to the
//! player who controls the permanent as the damage would be dealt. "Some effects replace damage dealt
//! to one battle, creature, planeswalker, or player with the same damage dealt to another battle,
//! creature, planeswalker, or player; such effects are called redirection effects."
//!
//! It is no prevention effect, so it applies to damage that can't be prevented too, and the same source
//! deals the damage. Once one has applied, the damage would be dealt to a player, so a second one
//! doesn't apply.
//!
//! Implements: none. The damage module declares the rule of redirection effects.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149

use super::{Candidate, Change, Damage, Key, Prevented};
use crate::card::ObjectAbility;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::State;

/// The ability at `by`, which is about the damage `p`, unless nobody controls what it would be dealt
/// to.
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    p: &Damage<L>,
    by: (L::Slot, ObjectAbility),
) -> Option<Candidate<L::Slot>> {
    controller(s, p.to).map(|_| Candidate {
        key: Key::Ability(by.0, by.1),
        change: Change::RedirectToController,
        at: 0,
        shown: Some(by.0),
    })
}

/// Has the damage `p` be dealt to the controller of the permanent it would be dealt to.
pub(super) fn apply<L: Layout>(s: &State<L>, p: &mut Damage<L>, counters: &Prevented<L>) {
    if let Some(player) = controller(s, p.to) {
        p.to = Recipient::Player(player);
        p.shielded = counters.shielded(p.to);
    }
}

/// Who controls the permanent that damage would be dealt `to`, if it is one and they are in the game
/// (see CR 614.9).
fn controller<L: Layout>(s: &State<L>, to: Recipient<L>) -> Option<Seat> {
    match to {
        Recipient::Permanent(object) => {
            Some(s.controller(object.slot)).filter(|&player| s.players().contains(player))
        }
        Recipient::Player(_) => None,
    }
}
