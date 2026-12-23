// Generated from the card store by `just card header`: notes go below the end marker.
//! Horde of Boggarts {3}{R}
//! Creature — Goblin, */*
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Horde of Boggarts's power and toughness are each equal to the number of red permanents you
//! control.
// End of the generated card header.
// Phase draft 7cdec2936d61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HordeOfBoggarts
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
        )],
    })])
    .card();
