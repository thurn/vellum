// Generated from the card store by `just card header`: notes go below the end marker.
//! Drumbellower {2}{W}
//! Creature — Spirit, 2/1
//!
//! Flying
//! Untap all creatures you control during each other player's untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(creature_you_control()),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Drumbellower
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&UNTAPS)])
    .card();
