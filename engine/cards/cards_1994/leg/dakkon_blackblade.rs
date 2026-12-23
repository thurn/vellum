// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakkon Blackblade {2}{W}{U}{U}{B}
//! Legendary Creature — Human Warrior, */*
//!
//! Dakkon Blackblade's power and toughness are each equal to the number of lands you control.
// End of the generated card header.
// Phase draft f5d21600d434: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakkonBlackblade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
