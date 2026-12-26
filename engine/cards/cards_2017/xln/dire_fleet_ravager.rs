// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Ravager {3}{B}{B}
//! Creature — Orc Pirate Wizard, 4/4
//!
//! Menace, deathtouch
//! When this creature enters, each player loses a third of their life, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetRavager
    .keywords(Keywords::DEATHTOUCH.union(Keywords::MENACE))
    .abilities(&[when_enters(&for_each_player(
        each_player(),
        &Effect::LoseLife {
            player: that_player(),
            amount: Amount::Fraction {
                of: &Amount::Life(that_player()),
                divisor: 3,
                round_up: true,
            },
        },
    ))])
    .card();
