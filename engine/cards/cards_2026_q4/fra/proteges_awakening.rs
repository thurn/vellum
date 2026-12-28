// Generated from the card store by `just card header`: notes go below the end marker.
//! Protege's Awakening {3}{U}
//! Sorcery
//!
//! Empower Jace 6. (Put six loyalty counters on a Jace token you control. If you don't control one,
//! first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
//! Draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtegesAwakening
    .abilities(&[
        Ability::spell().effect(&sequence(&[empower_jace(Amount::Fixed(6)), draw(you(), 1)]))
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
