// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Pyromancer {1}{R}
//! Creature — Lizard Wizard, 2/1
//!
//! When this creature enters, it deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread c958d6ac9807, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoPyromancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2))])
    .card();
