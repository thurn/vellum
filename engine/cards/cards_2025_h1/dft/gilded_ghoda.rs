// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Ghoda {1}{R}
//! Creature — Horse Mount, 2/2
//!
//! Whenever this creature attacks while saddled, create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GildedGhoda
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::saddle(1),
    ])
    .card()
    .creating(&[&TREASURE]);
