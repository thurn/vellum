// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampant Elephant {3}{W}
//! Creature — Elephant, 2/2
//!
//! {G}: Target creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (unread 90807c456bc3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampantElephant
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: this(),
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
