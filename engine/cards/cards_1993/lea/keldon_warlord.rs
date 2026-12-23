// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Warlord {2}{R}{R}
//! Creature — Human Barbarian, */*
//!
//! Keldon Warlord's power and toughness are each equal to the number of non-Wall creatures you
//! control.
// End of the generated card header.
// Phase draft f83b46d24936: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonWarlord
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
