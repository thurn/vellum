// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Caller {2}{U}{U}
//! Creature — Merfolk Wizard, 2/3
//!
//! When this creature enters, tap all creatures target opponent controls.
// End of the generated card header.
// Provisional (unread 2d8f07335dce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestCaller
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&Effect::Tap(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::CREATURE),
        )))])
    .card();
