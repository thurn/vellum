// Generated from the card store by `just card header`: notes go below the end marker.
//! Immortal Phoenix {4}{R}{R}
//! Creature — Phoenix, 5/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature dies, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread cfe1b98fa546, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmortalPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
