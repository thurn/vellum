// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Swarm {3}{U}
//! Creature — Faerie, */*
//!
//! Flying
//! Faerie Swarm's power and toughness are each equal to the number of blue permanents you control.
// End of the generated card header.
// Phase draft fe7ed22c6cad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLUE),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLUE),
            ]))),
        )],
    })])
    .card();
