// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Diffusion {1}{R}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! This creature can block creatures with shadow as though it had shadow.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfDiffusion
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksAsThoughShadow(this()),
        when: When::AsUsual,
    })])
    .card();
