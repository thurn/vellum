// Generated from the card store by `just card header`: notes go below the end marker.
//! Crusader of Odric {2}{W}
//! Creature — Human Soldier, */*
//!
//! Crusader of Odric's power and toughness are each equal to the number of creatures you control.
// End of the generated card header.
// Phase draft 29468becf773: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrusaderOfOdric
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
