// Generated from the card store by `just card header`: notes go below the end marker.
//! Luxurious Locomotive {5}
//! Artifact — Vehicle, 6/5
//!
//! Whenever this Vehicle attacks, create a Treasure token for each creature that crewed it this
//! turn. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
//! Crew 1. Activate only once each turn. (Tap any number of creatures you control with total power
//! 1 or more: This Vehicle becomes an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LuxuriousLocomotive
    .abilities(&[
        whenever_attacks(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Paid(PaidAmount::CrewersThisTurn),
            Arrival::NONE,
        )),
        Ability::crew(1).once_each_turn(),
    ])
    .card()
    .creating(&[&TREASURE]);
