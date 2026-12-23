// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, New Champion {2}{R}
//! Legendary Creature — Spider Human Hero, 3/3
//!
//! Reach
//! Whenever you discard one or more cards, Spider-Man deals that much damage to any target.
// End of the generated card header.
// Phase draft 2ed3f1e07c73: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpiderManNewChampion
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched())
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();
