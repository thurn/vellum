// Generated from the card store by `just card header`: notes go below the end marker.
//! Crowd of Cinders {3}{B}
//! Creature — Elemental, */*
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Crowd of Cinders's power and toughness are each equal to the number of black permanents you
//! control.
// End of the generated card header.
// Phase draft aa4963ead259: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrowdOfCinders
    .keywords(Keywords::FEAR)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
        )],
    })])
    .card();
