// Generated from the card store by `just card header`: notes go below the end marker.
//! Sami's Curiosity {G}
//! Sorcery
//!
//! You gain 2 life. Create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token:
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (unread b15722db72ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::SamisCuriosity
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 2),
        create_tokens(you(), &LANDER, 1),
    ]))])
    .card()
    .creating(&[&LANDER]);
