// Generated from the card store by `just card header`: notes go below the end marker.
//! Siegebreaker Giant {3}{R}{R}
//! Creature — Giant Warrior, 6/3
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! {3}{R}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 3c8ac4753868, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegebreakerGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
