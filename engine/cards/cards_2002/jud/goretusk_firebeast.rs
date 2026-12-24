// Generated from the card store by `just card header`: notes go below the end marker.
//! Goretusk Firebeast {5}{R}
//! Creature — Elemental Boar Beast, 2/2
//!
//! When this creature enters, it deals 4 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread c1e977d6a70c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoretuskFirebeast
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(4))])
    .card();
