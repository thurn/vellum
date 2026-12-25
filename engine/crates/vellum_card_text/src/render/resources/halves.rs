//! Which way half of what a player has is rounded.

use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// Which way it is rounded, where `count` is half the permanents that `filter` accepts and the
/// player who sacrifices them controls: "half the non-God creatures they control, rounded down".
pub(super) fn half_of_theirs(
    sacrificer: Players,
    filter: Filter,
    count: Amount,
) -> Option<&'static str> {
    let Amount::Half {
        of:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter: counted,
            }),
        round_up,
    } = count
    else {
        return None;
    };
    let theirs = **players == Players::ThatPlayer || **players == sacrificer;
    (theirs && *counted == filter).then_some(if round_up { "up" } else { "down" })
}

/// Which way it is rounded, where `count` is half the cards in the hand of the player who
/// discards them: "target opponent discards half the cards in their hand, rounded up".
pub(super) fn half_of_their_hand(discarder: Players, count: Amount) -> Option<&'static str> {
    let Amount::Half {
        of:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }),
        round_up,
    } = count
    else {
        return None;
    };
    (**players == discarder).then_some(if round_up { "up" } else { "down" })
}
