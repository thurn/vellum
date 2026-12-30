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
    let theirs =
        **players == discarder || (**players == Players::ThatPlayer && discarder.is_each());
    theirs.then_some(if round_up { "up" } else { "down" })
}

/// "Half", "a third of": how Oracle text names one part of `divisor`.
pub(in crate::render) fn part_name(divisor: u8) -> String {
    match divisor {
        2 => "half".to_owned(),
        3 => "a third of".to_owned(),
        4 => "a quarter of".to_owned(),
        5 => "a fifth of".to_owned(),
        10 => "a tenth of".to_owned(),
        n => format!("1/{n} of"),
    }
}

/// The share and the way it is rounded, where `count` is `1/divisor` of the permanents that
/// `filter` accepts and the player who sacrifices them controls: "a tenth of the creatures they
/// control of their choice, rounded up".
pub(super) fn fraction_of_theirs(
    sacrificer: Players,
    filter: Filter,
    count: Amount,
) -> Option<(u8, &'static str)> {
    let Amount::Fraction {
        of:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter: counted,
            }),
        divisor,
        round_up,
    } = count
    else {
        return None;
    };
    let theirs = **players == Players::ThatPlayer || **players == sacrificer;
    (theirs && *counted == filter).then_some((divisor, if round_up { "up" } else { "down" }))
}
