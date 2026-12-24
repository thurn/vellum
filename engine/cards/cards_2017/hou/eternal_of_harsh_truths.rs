// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal of Harsh Truths {2}{U}
//! Creature — Zombie Cleric, 1/3
//!
//! Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
//! Whenever this creature attacks and isn't blocked, draw a card.
// End of the generated card header.
// Provisional (unread a4c4d337fba8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalOfHarshTruths
    .abilities(&[
        Ability::afflict(2),
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&draw(you(), 1)),
    ])
    .card();
