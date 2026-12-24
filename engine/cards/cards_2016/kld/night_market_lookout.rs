// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Market Lookout {B}
//! Creature — Human Rogue, 1/1
//!
//! Whenever this creature becomes tapped, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread cfa833326256, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightMarketLookout
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
