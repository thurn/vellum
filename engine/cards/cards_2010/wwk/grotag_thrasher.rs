// Generated from the card store by `just card header`: notes go below the end marker.
//! Grotag Thrasher {4}{R}
//! Creature — Lizard, 3/3
//!
//! Whenever this creature attacks, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread ab8fce88c048, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrotagThrasher
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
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
