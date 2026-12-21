// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Petitioner {1}{G}{G}
//! Creature — Human Druid, 2/2
//!
//! When this creature enters, you gain life equal to your devotion to green. (Each {G} in the mana
//! costs of permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Phase draft f2418a479a4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetessanPetitioner
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Devotion {
            players: Players::You,
            colors: Colors::GREEN,
        },
    })])
    .card();
