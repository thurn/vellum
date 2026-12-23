// Generated from the card store by `just card header`: notes go below the end marker.
//! Honden of Night's Reach {3}{B}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, target opponent discards a card for each Shrine you control.
// End of the generated card header.
// Phase draft ce389f88a9ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HondenOfNightsReach
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Discard {
                player: target_player(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Shrine),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();
