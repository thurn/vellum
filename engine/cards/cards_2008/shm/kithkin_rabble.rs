// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Rabble {3}{W}
//! Creature — Kithkin, */*
//!
//! Vigilance
//! Kithkin Rabble's power and toughness are each equal to the number of white permanents you
//! control.
// End of the generated card header.
// Phase draft 8a07c333ed94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinRabble
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ]))),
        )],
    })])
    .card();
