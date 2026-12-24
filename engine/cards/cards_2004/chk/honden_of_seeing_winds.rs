// Generated from the card store by `just card header`: notes go below the end marker.
//! Honden of Seeing Winds {4}{U}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, draw a card for each Shrine you control.
// End of the generated card header.
// Provisional (unread 6b99651d8b71, rulings, ui): `just set debt` says what is left to settle.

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
