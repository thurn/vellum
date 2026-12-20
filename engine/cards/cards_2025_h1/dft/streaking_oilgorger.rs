// Generated from the card store by `just card header`: notes go below the end marker.
//! Streaking Oilgorger {4}{B}
//! Creature — Vampire, 3/3
//!
//! Flying, haste
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — This creature has lifelink.
// End of the generated card header.
// Phase draft 52f563f00598: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreakingOilgorger
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        })),
    ])
    .card();
