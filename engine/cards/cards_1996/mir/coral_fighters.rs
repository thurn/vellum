// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Fighters {1}{U}
//! Creature — Merfolk Soldier, 1/1
//!
//! Whenever this creature attacks and isn't blocked, look at the top card of defending player's
//! library. You may put that card on the bottom of that player's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralFighters
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .effect(&fateseal(you(), Players::DefendingPlayer))])
    .card();
