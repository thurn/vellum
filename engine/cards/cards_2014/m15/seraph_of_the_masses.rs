// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph of the Masses {5}{W}{W}
//! Creature — Angel, */*
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying
//! Seraph of the Masses's power and toughness are each equal to the number of creatures you
//! control.
// End of the generated card header.
// Phase draft fdb9e4171317: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeraphOfTheMasses
    .keywords(Keywords::CONVOKE.union(Keywords::FLYING))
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
