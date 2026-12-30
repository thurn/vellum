// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Nightstalker {3}{B}{B}
//! Creature — Nightstalker, 3/2
//!
//! When this creature enters, you may have target opponent sacrifice a creature of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatoryNightstalker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&may(
            you(),
            &sacrifice_chosen(target_player(), creature(), 1),
        ))])
    .card();
