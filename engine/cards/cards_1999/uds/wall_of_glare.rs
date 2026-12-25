// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Glare {1}{W}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! This creature can block any number of creatures.
// End of the generated card header.
// Provisional (unread 4ae952af381a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfGlare
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAnyNumber(Objects::This),
        when: When::AsUsual,
    })])
    .card();
