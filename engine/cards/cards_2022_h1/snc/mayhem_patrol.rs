// Generated from the card store by `just card header`: notes go below the end marker.
//! Mayhem Patrol {1}{R}
//! Creature — Devil Warrior, 1/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, target creature gets +1/+0 until end of turn.
//! Blitz {1}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread f2a0cefffaa3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MayhemPatrol
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .card();
