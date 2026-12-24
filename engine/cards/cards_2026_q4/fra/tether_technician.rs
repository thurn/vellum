// Generated from the card store by `just card header`: notes go below the end marker.
//! Tether Technician {4}{R}
//! Creature — Minotaur Artificer, 4/5
//!
//! Reach
//! When this creature enters, you may discard a card. When you do, this creature deals 2 damage to
//! any target.
// End of the generated card header.
// Provisional (unread 4858589f7ef8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetherTechnician
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
