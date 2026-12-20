// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Disciple {2}{G}{G}
//! Creature — Centaur Archer, 3/3
//!
//! When this creature enters, you gain life equal to your devotion to green. (Each {G} in the mana
//! costs of permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Phase draft 6903a152e2c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyleasDisciple
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Devotion {
            players: Players::You,
            colors: Colors::GREEN,
        },
    })])
    .card();
