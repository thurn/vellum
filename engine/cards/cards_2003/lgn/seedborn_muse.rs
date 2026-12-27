// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedborn Muse {3}{G}{G}
//! Creature — Spirit, 2/4
//!
//! Untap all permanents you control during each other player's untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(Filter::Whose(&Players::You)),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};
pub static CARD: CardDef = Printed::SeedbornMuse
    .abilities(&[Ability::rule_change(&UNTAPS)])
    .card();
