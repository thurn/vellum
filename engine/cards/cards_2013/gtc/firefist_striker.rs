// Generated from the card store by `just card header`: notes go below the end marker.
//! Firefist Striker {1}{R}
//! Creature — Human Soldier, 2/1
//!
//! Battalion — Whenever this creature and at least two other creatures attack, target creature
//! can't block this turn.
// End of the generated card header.
// Provisional (unread d3c21b18ea2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirefistStriker
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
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
