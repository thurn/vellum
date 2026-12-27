// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunt Down {G}
//! Sorcery
//!
//! Target creature blocks target creature this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntDown
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: nth_target(1),
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
