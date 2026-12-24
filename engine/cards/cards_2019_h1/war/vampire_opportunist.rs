// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Opportunist {1}{B}
//! Creature — Vampire, 2/1
//!
//! {6}{B}: Each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 03f45661587c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireOpportunist
    .abilities(&[
        Ability::activated(Cost::mana(mana("{6}{B}"))).effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ])),
    ])
    .card();
