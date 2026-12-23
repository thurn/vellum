// Generated from the card store by `just card header`: notes go below the end marker.
//! Molimo, Maro-Sorcerer {4}{G}{G}{G}
//! Legendary Creature — Elemental Sorcerer, */*
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Molimo's power and toughness are each equal to the number of lands you control.
// End of the generated card header.
// Phase draft 51317e7dd796: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MolimoMaroSorcerer
    .keywords(Keywords::TRAMPLE)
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
