// Generated from the card store by `just card header`: notes go below the end marker.
//! Imaginary Pet {1}{U}
//! Creature — Illusion, 4/4
//!
//! At the beginning of your upkeep, if you have a card in hand, return this creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImaginaryPet
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&exists(&hand_of(&Players::You)))
            .effect(&return_to_hand(this())),
    ])
    .card();
