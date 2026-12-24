// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Roughrider {2}{R}{W}{B}
//! Creature — Orc Warrior, 5/4
//!
//! Whenever this creature attacks, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread d2bf0f23f831, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduRoughrider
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
