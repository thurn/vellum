// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Phoenix {4}{R}{R}
//! Creature — Phoenix, 3/4
//!
//! Flying
//! When this creature dies, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 36c058b9265e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
