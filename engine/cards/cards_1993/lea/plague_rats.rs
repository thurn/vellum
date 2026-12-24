// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Rats {2}{B}
//! Creature — Rat, */*
//!
//! Plague Rats's power and toughness are each equal to the number of creatures named Plague Rats on
//! the battlefield.
// End of the generated card header.
// Provisional (unread 9d8c10770086, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueRats
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
                Filter::Named("Plague Rats"),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
                Filter::Named("Plague Rats"),
            ]))),
        )],
    })])
    .card();
