// Generated from the card store by `just card header`: notes go below the end marker.
//! Niblis of the Urn {1}{W}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Whenever this creature attacks, you may tap target creature.
// End of the generated card header.
// Provisional (unread a80c0ffad2e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiblisOfTheUrn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
