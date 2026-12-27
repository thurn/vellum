// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwinding Clock {4}
//! Artifact
//!
//! Untap all artifacts you control during each other player's untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::UnwindingClock
    .abilities(&[Ability::rule_change(&UNTAPS)])
    .card();
