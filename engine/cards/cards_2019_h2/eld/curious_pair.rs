// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Pair {1}{G}
//! Creature — Human Peasant, 1/3
//!
//! Treats to Share {G}
//! Sorcery — Adventure
//!
//! Create a Food token. (Then exile this card. You may cast the creature later from exile. A Food
//! token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Phase draft 76dfc0e39ba1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = card_with_shape(
    Card::CuriousPair,
    PrintedShape::CuriousPair,
    &[
        Printed::CuriousPair,
        Printed::TreatsToShare.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &FOOD,
            1,
        ))]),
    ],
)
.creating(&[&FOOD]);
