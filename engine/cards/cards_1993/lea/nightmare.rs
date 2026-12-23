// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare {5}{B}
//! Creature — Nightmare Horse, */*
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Nightmare's power and toughness are each equal to the number of Swamps you control.
// End of the generated card header.
// Phase draft d56aedb26a72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nightmare
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
