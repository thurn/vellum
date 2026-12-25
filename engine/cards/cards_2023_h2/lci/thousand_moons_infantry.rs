// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand Moons Infantry {2}{W}
//! Creature — Human Soldier, 2/4
//!
//! Untap this creature during each other player's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Untap this creature during each other player's untap step."
static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: Objects::This,
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ThousandMoonsInfantry
    .abilities(&[Ability::rule_change(&UNTAPS)])
    .card();
