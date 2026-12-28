// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorgrass Screen {1}
//! Artifact Creature — Wall, 2/1
//!
//! Defender (This creature can't attack.)
//! This creature blocks each combat if able.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RazorgrassScreen
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksAnyIfAble(Objects::This),
        when: When::AsUsual,
    })])
    .card();
