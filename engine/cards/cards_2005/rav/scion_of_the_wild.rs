// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of the Wild {1}{G}{G}
//! Creature — Avatar, */*
//!
//! Scion of the Wild's power and toughness are each equal to the number of creatures you control.
// End of the generated card header.
// Phase draft 868d70f3b2f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfTheWild
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
