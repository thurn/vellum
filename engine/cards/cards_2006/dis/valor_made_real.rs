// Generated from the card store by `just card header`: notes go below the end marker.
//! Valor Made Real {W}
//! Instant
//!
//! Target creature can block any number of creatures this turn.
// End of the generated card header.
// Provisional (unread f022fceb999a, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValorMadeReal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlockAnyNumber(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
