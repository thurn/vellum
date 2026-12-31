// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurr Jackal {R}
//! Creature — Jackal, 1/1
//!
//! {T}: Target creature can't be regenerated this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurrJackal
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Regenerate(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
