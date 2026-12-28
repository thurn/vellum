// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormfang Behemoth {3}{U}{U}
//! Creature — Nightmare Fish Beast, 5/5
//!
//! When this creature enters, exile all cards from your hand.
//! When this creature leaves the battlefield, return the exiled cards to their owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormfangBehemoth
    .abilities(&[
        when_enters(&exile_linked(hand_of(&Players::You))),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .card();
