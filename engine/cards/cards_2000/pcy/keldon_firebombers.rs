// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Firebombers {3}{R}{R}
//! Creature — Human Soldier, 3/3
//!
//! When this creature enters, each player sacrifices all lands they control except for three.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::KeldonFirebombers
    .abilities(&[when_enters(&Effect::Keep(KeepEffect::Exactly {
        players: each_player(),
        among: Filter::Types(Types::LAND),
        count: 3,
    }))])
    .card();
