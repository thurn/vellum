// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Duelist {3}{R}
//! Creature — Vampire Warrior, 3/2
//!
//! Haste
//! When this creature enters, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 8dfd44ba023e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoldarenDuelist
    .keywords(Keywords::HASTE)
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
