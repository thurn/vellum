// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo, Fellow Conspirator {2}{G}
//! Legendary Creature — Halfling Citizen, 2/3
//!
//! If you would create a Food token, instead create a Food token and a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BilboFellowConspirator
    .abilities(&[Ability::replacing(&Replacement::plus_token_to_subtype(
        Players::You,
        Subtype::Food,
        &TREASURE,
    ))])
    .card()
    .creating(&[&TREASURE]);
