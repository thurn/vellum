// Generated from the card store by `just card header`: notes go below the end marker.
//! Peregrin Took {2}{G}
//! Legendary Creature — Halfling Citizen, 2/3
//!
//! If one or more tokens would be created under your control, those tokens plus an additional Food
//! token are created instead. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
//! Sacrifice three Foods: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::PeregrinTook
    .abilities(&[
        Ability::replacing(&Replacement::plus_token(Players::You, &FOOD)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Food),
            3,
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&FOOD]);
