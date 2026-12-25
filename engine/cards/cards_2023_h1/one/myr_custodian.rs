// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Custodian {3}
//! Artifact Creature — Myr, 2/3
//!
//! When this creature enters, scry 2. Then each opponent may scry 1. (To scry X, a player looks at
//! the top X cards of their library, then puts any number of them on the bottom and the rest on top
//! in any order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrCustodian
    .abilities(&[when_enters(&sequence(&[
        scry(you(), 2),
        Effect::ForEachPlayer {
            players: Players::EachOpponent,
            starting_with_you: false,
            effect: &may(that_player(), &scry(that_player(), 1)),
        },
    ]))])
    .card();
