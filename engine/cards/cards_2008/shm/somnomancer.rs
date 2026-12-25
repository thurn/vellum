// Generated from the card store by `just card header`: notes go below the end marker.
//! Somnomancer {1}{W/U}
//! Creature — Kithkin Wizard, 2/1
//!
//! When this creature enters, you may tap target creature.
// End of the generated card header.
// Provisional (unread 4a9618fbcb1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Somnomancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
