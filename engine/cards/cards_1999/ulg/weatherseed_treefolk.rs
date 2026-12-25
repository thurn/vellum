// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherseed Treefolk {2}{G}{G}{G}
//! Creature — Treefolk, 5/3
//!
//! Trample
//! When this creature dies, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 17c95f2ffe6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatherseedTreefolk
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
