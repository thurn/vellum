// Generated from the card store by `just card header`: notes go below the end marker.
//! Honden of Seeing Winds {4}{U}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, draw a card for each Shrine you control.
// End of the generated card header.
// Phase draft 6b99651d8b71: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HondenOfSeeingWinds
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Shrine),
                Filter::Whose(&Players::You),
            ]))),
        }),
    ])
    .card();
