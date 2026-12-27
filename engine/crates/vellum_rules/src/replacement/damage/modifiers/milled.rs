//! Who mills cards for damage that a static ability replaces, and how many for each damage:
//! players an ability names that prevents the damage ([`Rewrite::PreventAndMill`],
//! [`Rewrite::PreventAndMillTimes`]), or the player who would be dealt it
//! ([`Rewrite::InsteadDamagedPlayerMills`]).
//!
//! Implements: none. Reads the rewrites that its parent module gathers.

use super::super::{Change, Damage};
use crate::PlayerSet;
use crate::card::Rewrite;
use crate::filter::is_for;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::State;

/// What `rewrite`, of an ability of the permanent in `slot`, does to the damage `p`, where it has
/// players mill cards for it. Damage that is not `preventable` is dealt, and the players of a
/// prevention effect mill all the same (see CR 615.12). "Instead that player mills that many
/// cards" prevents nothing: it replaces such damage too (see CR 614.1a).
pub(super) fn change<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    p: &Damage<L>,
    preventable: bool,
    rewrite: Rewrite,
) -> Option<Change> {
    let you = s.controller(slot);
    let named = |players| s.players().filter(|player| is_for(&players, player, you));
    let (mills, replaces) = match (rewrite, p.to) {
        (Rewrite::PreventAndMill(players), _) => ((named(players), 1), preventable),
        (Rewrite::PreventAndMillTimes { players, times }, _) => {
            ((named(players), times), preventable)
        }
        (Rewrite::InsteadDamagedPlayerMills, Recipient::Player(player)) => {
            ((PlayerSet::only(player), 1), true)
        }
        _ => return None,
    };
    Some(Change::PreventForMill {
        mills,
        prevents: replaces,
    })
}
