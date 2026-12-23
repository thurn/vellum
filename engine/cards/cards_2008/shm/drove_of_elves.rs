// Generated from the card store by `just card header`: notes go below the end marker.
//! Drove of Elves {3}{G}
//! Creature — Elf, */*
//!
//! Hexproof
//! Drove of Elves's power and toughness are each equal to the number of green permanents you
//! control.
// End of the generated card header.
// Phase draft 97389f8c7dc1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DroveOfElves
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
        )],
    })])
    .card();
