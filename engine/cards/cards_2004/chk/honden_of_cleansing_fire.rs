// Generated from the card store by `just card header`: notes go below the end marker.
//! Honden of Cleansing Fire {3}{W}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, you gain 2 life for each Shrine you control.
// End of the generated card header.
// Phase draft dd5696b134b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HondenOfCleansingFire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Shrine),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            },
        ),
    ])
    .card();
