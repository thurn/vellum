// Generated from the card store by `just card header`: notes go below the end marker.
//! Drove of Elves {3}{G}
//! Creature — Elf, */*
//!
//! Hexproof
//! Drove of Elves's power and toughness are each equal to the number of green permanents you
//! control.
// End of the generated card header.
// Provisional (unread 97389f8c7dc1, rulings, ui): `just set debt` says what is left to settle.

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
