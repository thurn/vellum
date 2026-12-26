// Generated from the card store by `just card header`: notes go below the end marker.
//! Eager Construct {2}
//! Artifact Creature — Construct, 2/2
//!
//! When this creature enters, each player may scry 1. (To scry 1, look at the top card of your
//! library, then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread da26d1f47eda, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EagerConstruct
    .abilities(&[when_enters(&for_each_player(
        each_player(),
        &may(that_player(), &scry(that_player(), 1)),
    ))])
    .card();
