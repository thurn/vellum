// Generated from the card store by `just card header`: notes go below the end marker.
//! Niblis of the Mist {2}{W}
//! Creature — Spirit, 2/1
//!
//! Flying
//! When this creature enters, you may tap target creature.
// End of the generated card header.
// Provisional (unread c25dbacd7bef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiblisOfTheMist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
