// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortus Strider {1}{U}{B}
//! Creature — Skeleton, 1/1
//!
//! When this creature dies, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread f286a4165a8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MortusStrider
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
