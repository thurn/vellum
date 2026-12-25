// Generated from the card store by `just card header`: notes go below the end marker.
//! Meriadoc Brandybuck {1}{G}
//! Legendary Creature — Halfling Citizen, 2/2
//!
//! Whenever one or more Halflings you control attack a player, create a Food token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::MeriadocBrandybuck
    .abilities(&[Ability::triggered(
        &const {
            Trigger::attack_with(
                Players::You,
                Filter::Subtype(Subtype::Halfling),
                Declared::at_least(1).at_player(),
            )
        },
    )
    .effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
