//! Whose graveyard a card arrives in or leaves, for the triggers that read it.
//!
//! Implements: none. Reads the players of the graveyard triggers its parent module matches.

use super::subject::MatchSubject;
use crate::card::{Players, Words};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State, TriggerInfo};
use vellum_kernel::Number as _;

/// The player whose graveyard `object` was put into: the card's owner (see [CR 404.1]): "Any
/// object that's countered, discarded, destroyed, or sacrificed is put on top of its owner's
/// graveyard".
///
/// In the shared-deck format a card in the shared graveyard has no owner. A card put into it
/// is read for the player who put it there, whom the zone-change pipeline makes its owner while
/// its event is matched ([`crate::replacement::event`]'s shared steps), so an ability that says
/// "your graveyard" triggers once, for that player.
///
/// [CR 404.1]: https://yawgatog.com/resources/magic-rules/#R4041
#[inline]
pub(super) fn owner<L: Layout>(s: &State<L>, object: ObjectRef<L>) -> Option<Seat> {
    s.object(object.slot).owner()
}

/// The player whose zone `object` is leaving for an ability controlled by `you` that asks about
/// `whose`, or `None` if no such player matches.
///
/// In the shared-deck format a card in the shared graveyard or library has no owner, and leaving
/// it leaves every player's zone ("Anything referring to 'your' graveyard or library is
/// referencing the shared zone"), so it matches once: for `you` if `whose` names them, and
/// otherwise for the first seated player it names.
///
/// The cards of a player who has left the game match nothing as they leave with that player
/// (see CR 800.4a). A ruling on Erebos's Titan says so: "In a multiplayer game, the last ability
/// won't trigger when a player with a creature card in their graveyard leaves the game."
pub(super) fn leaving<L: Layout>(
    s: &State<L>,
    object: ObjectRef<L>,
    whose: &Players,
    you: Seat,
) -> Option<Seat> {
    if s.shares_zones() {
        let named = |player: &Seat| s.is_for(whose, *player, you);
        Some(you)
            .filter(named)
            .or_else(|| s.players().in_seat_order().find(named))
    } else {
        s.object(object.slot)
            .owner()
            .filter(|&player| s.is_for(whose, player, you) && s.players().contains(player))
    }
}

/// Matches a card's arrival in a graveyard. See CR 111.6: "A token isn't a card".
pub(super) fn arrival<L: Layout>(
    s: &State<L>,
    object: ObjectRef<L>,
    whose: &Players,
    subject: &MatchSubject<'_, L>,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    owner(s, object)
        .filter(|&player| {
            s.is_for(whose, player, subject.controller)
                && !s.object(object.slot).is_token()
                && subject.matches(object, words)
        })
        .map(|player| TriggerInfo::new(Some(object), player, L::Count::ZERO))
}

/// Matches a card that is leaving a graveyard, before it moves (see CR 603.10a). See CR 111.6: "A
/// token isn't a card".
#[cold]
#[inline(never)]
pub(super) fn departure<L: Layout>(
    s: &State<L>,
    object: ObjectRef<L>,
    whose: &Players,
    subject: &MatchSubject<'_, L>,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    leaving(s, object, whose, subject.controller)
        .filter(|_| !s.object(object.slot).is_token() && subject.matches(object, words))
        .map(|player| TriggerInfo::new(Some(object), player, L::Count::ZERO))
}
