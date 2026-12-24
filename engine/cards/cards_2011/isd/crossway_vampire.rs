// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossway Vampire {1}{R}{R}
//! Creature — Vampire, 3/2
//!
//! When this creature enters, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread d15727aa0001, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosswayVampire
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
