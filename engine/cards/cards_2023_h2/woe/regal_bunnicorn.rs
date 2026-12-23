// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Bunnicorn {1}{W}
//! Creature — Rabbit Unicorn, */*
//!
//! Regal Bunnicorn's power and toughness are each equal to the number of nonland permanents you
//! control.
// End of the generated card header.
// Phase draft f23840146b8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalBunnicorn
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
