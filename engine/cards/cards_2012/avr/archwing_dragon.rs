// Generated from the card store by `just card header`: notes go below the end marker.
//! Archwing Dragon {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste
//! At the beginning of the end step, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread dd9c934ad9dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchwingDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
    ])
    .card();
