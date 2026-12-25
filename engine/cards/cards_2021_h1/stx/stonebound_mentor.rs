// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonebound Mentor {1}{R}{W}
//! Creature — Spirit Advisor, 3/3
//!
//! Whenever one or more cards leave your graveyard, scry 1.
// End of the generated card header.
// Provisional (unread 8b8bb02b66f5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneboundMentor
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&scry(you(), 1))])
    .card();
