// Generated from the card store by `just card header`: notes go below the end marker.
//! Sami's Curiosity {G}
//! Sorcery
//!
//! You gain 2 life. Create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token:
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Phase draft b15722db72ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::SamisCuriosity
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 2),
        create_tokens(you(), &LANDER, 1),
    ]))])
    .card()
    .creating(&[&LANDER]);
