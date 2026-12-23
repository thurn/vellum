// Generated from the card store by `just card header`: notes go below the end marker.
//! Drift of the Dead {3}{B}
//! Creature — Wall, */*
//!
//! Defender (This creature can't attack.)
//! Drift of the Dead's power and toughness are each equal to the number of snow lands you control.
// End of the generated card header.
// Phase draft 10063973a1ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DriftOfTheDead
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::SNOW),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::SNOW),
            ]))),
        )],
    })])
    .card();
