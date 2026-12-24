// Generated from the card store by `just card header`: notes go below the end marker.
//! Summit Intimidator {3}{R}
//! Creature — Yeti, 4/3
//!
//! Reach
//! When this creature enters, target creature can't block this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummitIntimidator
    .keywords(Keywords::REACH)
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
