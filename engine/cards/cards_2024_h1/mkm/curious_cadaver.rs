// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Cadaver {2}{U}{B}
//! Creature — Zombie Detective, 3/1
//!
//! Flying
//! When you sacrifice a Clue, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuriousCadaver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
            )
        },
    )
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
