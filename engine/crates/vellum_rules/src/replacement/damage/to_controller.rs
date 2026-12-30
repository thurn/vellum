//! "All damage that would be dealt to enchanted creature is dealt to its controller instead."
//! ([`Rewrite::DealtToItsController`]) and "If an instant or sorcery spell would deal damage to you, it
//! deals that damage to its controller instead." ([`Rewrite::DealtToSourceController`]): redirections
//! (see [CR 614.9]) of a static ability to the player who controls the permanent, or the source, as the
//! damage would be dealt. "Some effects replace damage dealt
//! to one battle, creature, planeswalker, or player with the same damage dealt to another battle,
//! creature, planeswalker, or player; such effects are called redirection effects."
//!
//! It is no prevention effect, so it applies to damage that can't be prevented too, and the same source
//! deals the damage. Once one has applied, the damage would be dealt to a player, or to the controller of
//! the source, so a second one of the same kind doesn't apply.
//!
//! Implements: none. The damage module declares the rule of redirection effects.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149

use super::{Candidate, Change, Damage, Key, Prevented, source_controller};
use crate::card::ObjectAbility;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::State;

use vellum_card::Rewrite;

/// The ability at `by`, whose `rewrite` is one of the two and which is about the damage `p`, unless
/// nobody controls what is asked about, or that player would be dealt the damage already.
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    p: &Damage<L>,
    rewrite: Rewrite,
    by: (L::Slot, ObjectAbility),
) -> Option<Candidate<L::Slot>> {
    let change = if rewrite == Rewrite::DealtToSourceController {
        Change::RedirectToSourceController
    } else {
        Change::RedirectToController
    };
    dealt_to(s, p, change)
        .filter(|&player| p.to != Recipient::Player(player))
        .map(|_| Candidate {
            key: Key::Ability(by.0, by.1),
            change,
            at: 0,
            shown: Some(by.0),
        })
}

/// The redirection `by` of a resolved effect that has all of the damage `p` dealt to the
/// controller of its source ([`Rewrite::RedirectAllToController`]), which it is not used up by.
pub(super) fn lasting<L: Layout>(
    s: &State<L>,
    p: &Damage<L>,
    by: Key<L::Slot>,
    shown: Option<L::Slot>,
) -> Option<Candidate<L::Slot>> {
    let change = Change::RedirectToSourceController;
    dealt_to(s, p, change)
        .filter(|&player| p.to != Recipient::Player(player))
        .map(|_| Candidate {
            key: by,
            change,
            at: 0,
            shown,
        })
}

/// Has the damage `p` be dealt to the player that `change` names.
pub(super) fn apply<L: Layout>(
    s: &State<L>,
    p: &mut Damage<L>,
    change: Change,
    counters: &Prevented<L>,
) {
    if let Some(player) = dealt_to(s, p, change) {
        p.to = Recipient::Player(player);
        p.shielded = counters.shielded(p.to);
    }
}

/// Who controls the source of `p`, or else the permanent that it would be dealt to, as `change` says,
/// if someone does and they are in the game (see CR 614.9).
fn dealt_to<L: Layout>(s: &State<L>, p: &Damage<L>, change: Change) -> Option<Seat> {
    let player = match p.to {
        _ if change == Change::RedirectToSourceController => source_controller(s, p.source),
        Recipient::Permanent(object) => Some(s.controller(object.slot)),
        Recipient::Player(_) => None,
    };
    player.filter(|&player| s.players().contains(player))
}
