//! Which players a [`Players`] names outside a resolution, and whose an object is.
//!
//! Implements: CR 102.2

use vellum_card::{Players, Zone};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

#[cfg(doc)]
use super::Filter;

/// Whether the engine reads `players` where no spell or ability is resolving: in a filter, a
/// trigger or a rule a static ability changes. It reads "you", "each opponent" and "each
/// player", which a player and the reader's controller settle. The rest need a resolution
/// (a target, "that player") or an object to ask (its controller, its owner), and are read by
/// the interpreter alone; a game's card table is built only from cards that say none of them
/// here ([`crate::table::TableError::Players`], [`crate::listener::Unmatched::Whose`]).
#[inline]
pub const fn reads(players: &Players) -> bool {
    matches!(
        players,
        Players::You | Players::EachOpponent | Players::EachPlayer
    )
}

/// Whether the player who controls the object in `slot` owns it ([`Filter::OwnedByController`]; see
/// CR 108.3: "The owner of a card in the game is the player who started the game with it in their
/// deck."). Only a permanent or a spell has a controller to compare, and an object with no owner
/// counts as owned.
#[cold]
#[inline(never)]
pub(super) fn owned_by_controller<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    let o = s.object(slot);
    let controller = if o.on_battlefield() {
        s.derived(slot).controller
    } else if o.zone == Zone::Stack {
        o.base_controller
    } else {
        return true;
    };
    o.owner.is_none_or(|owner| owner == controller)
}

/// Whether one of `players` owns the object in `slot`, or shares the zone it is in.
#[inline]
pub(super) fn owned<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
    x: u32,
) -> bool {
    let owner = s.object(slot).owner;
    owner.is_some_and(|owner| is_for_x(players, owner, you, x))
        || (s.zones.mask == 0 && owned_by_all(s, slot, players, you, x))
}

/// Whether `players` owns the object in `slot` in a game whose players share a library and a
/// graveyard: a card there is each player's. Out of line, so the per-player tests of
/// [`Filter::Owned`] and [`Filter::Whose`] stay as small as they were.
#[cold]
#[inline(never)]
pub(super) fn owned_by_all<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
    x: u32,
) -> bool {
    crate::state::is_shared(s.object(slot).zone) && s.seated().any(|p| is_for_x(players, p, you, x))
}

/// [`is_for`] for a filter's [`Filter::Whose`] or [`Filter::Owned`], which also reads
/// [`Players::Chosen`] against the chosen player's seat passed as `x`
/// ([`crate::chosen::ChosenValue::x`]), and [`Players::DefendingPlayer`] and
/// [`Players::ThatPlayer`] against the seat of the player a triggered ability carries, plus one.
#[inline]
pub(super) fn is_for_x(players: &Players, player: Seat, you: Seat, x: u32) -> bool {
    if let Players::Chosen | Players::DefendingPlayer | Players::ThatPlayer = players {
        x.checked_sub(1)
            .is_some_and(|seat| u32::from(player.get()) == seat)
    } else {
        is_for(players, player, you)
    }
}

/// Whether `player` is one of the players `players` names, read for `you`. Every reading of
/// a [`Players`] outside a resolution comes here: the controller or owner of an object
/// ([`Filter::Whose`]), a player a target may choose, the player of a trigger's event and a
/// player a rule is changed for.
///
/// # Panics
///
/// For players [`reads`] refuses, which nothing in a game's table says here.
#[inline]
pub fn is_for(players: &Players, player: Seat, you: Seat) -> bool {
    match players {
        // See CR 109.5: "The words 'you' and 'your' on an object refer to the object's
        // controller".
        Players::You => player == you,
        Players::EachOpponent => is_an_opponent(player, you),
        // See CR 102.1: "A player is one of the people in the game."
        Players::EachPlayer => true,
        Players::Target(_)
        | Players::ControllerOf(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::SubgameNonwinners
        | Players::Unable
        | Players::Unpaid
        | Players::DealtCombatDamageByThisThisTurn
        | Players::OpponentsWhoAttackedYou
        | Players::EachOther(_) => {
            unreachable!("the card table refuses these players outside a resolution")
        }
    }
}

/// [`Players::EachOpponent`]: whether `player` is one of `you`'s opponents ([CR 102.2]): "In a
/// two-player game, a player's opponent is the other player."
///
/// The one place that entry is read, and [`crate::State::opponents_of`] is the set it tests. With
/// more players and no teams every other player is an opponent, as written here. Between teams,
/// "the player's opponents are all players not on their team" (see [CR 102.3]): this function changes
/// then, and no card does.
///
/// [CR 102.2]: https://yawgatog.com/resources/magic-rules/#R1022
/// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
#[inline]
pub fn is_an_opponent(player: Seat, you: Seat) -> bool {
    player != you
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_is_among_the_players_named_for_you() {
        let (you, other) = (Seat::P0, Seat::P1);
        assert!(is_for(&Players::You, you, you));
        assert!(!is_for(&Players::You, other, you));
        assert!(is_for(&Players::EachOpponent, other, you));
        assert!(!is_for(&Players::EachOpponent, you, you));
        assert!(is_for(&Players::EachPlayer, you, you));
        assert!(is_for(&Players::EachPlayer, other, you));
    }
}
