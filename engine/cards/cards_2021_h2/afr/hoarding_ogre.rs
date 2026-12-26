// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoarding Ogre {3}{R}
//! Creature — Ogre, 3/3
//!
//! Whenever this creature attacks, roll a d20.
//! 1—9 | Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana
//! of any color.")
//! 10—19 | Create two Treasure tokens.
//! 20 | Create three Treasure tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HoardingOgre
    .abilities(&[whenever_attacks(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[create_tokens(you(), &TREASURE, 1)]),
            row(10, 19, &[create_tokens(you(), &TREASURE, 2)]),
            row(20, 20, &[create_tokens(you(), &TREASURE, 3)]),
        ],
    ))])
    .card()
    .creating(&[&TREASURE]);
