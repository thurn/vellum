// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethersworn Shieldmage {1}{W}{U}
//! Artifact Creature — Vedalken Wizard, 2/2
//!
//! Flash
//! When this creature enters, prevent all damage that would be dealt to artifact creatures this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherswornShieldmage
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&prevent_damage(
        Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Prevention::All,
        None,
        PreventSide::To,
        false,
    ))])
    .card();
