// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Cockroaches {1}{B}{B}
//! Creature — Insect, 1/1
//!
//! When this creature dies, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread ac1332d9e382, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessCockroaches
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
