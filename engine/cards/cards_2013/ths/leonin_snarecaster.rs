// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Snarecaster {1}{W}
//! Creature — Cat Soldier, 2/1
//!
//! When this creature enters, you may tap target creature.
// End of the generated card header.
// Provisional (unread aad3d72d9dd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninSnarecaster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
