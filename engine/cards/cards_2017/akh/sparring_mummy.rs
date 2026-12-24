// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparring Mummy {3}{W}
//! Creature — Zombie, 3/3
//!
//! When this creature enters, untap target creature.
// End of the generated card header.
// Provisional (unread da101779f648, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparringMummy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();
