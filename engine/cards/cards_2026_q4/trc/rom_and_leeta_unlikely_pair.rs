// Generated from the card store by `just card header`: notes go below the end marker.
//! Rom and Leeta, Unlikely Pair {3}{R}
//! Legendary Creature — Ferengi Bajoran, 4/3
//!
//! Seek out — Whenever you draw your second card each turn, create two tapped Treasure tokens.
// End of the generated card header.
// Provisional (unread 051393dcb3b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RomAndLeetaUnlikelyPair
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .effect(&create_tapped_tokens(you(), &TREASURE, 2)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .card()
    .creating(&[&TREASURE]);
