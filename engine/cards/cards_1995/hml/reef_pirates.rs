// Generated from the card store by `just card header`: notes go below the end marker.
//! Reef Pirates {1}{U}{U}
//! Creature — Zombie Pirate, 2/2
//!
//! Whenever this creature deals damage to an opponent, that player mills a card.
// End of the generated card header.
// Provisional (unread 4ad42ea5a2e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReefPirates
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&mill(that_player(), 1))
    ])
    .card();
