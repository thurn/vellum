// Generated from the card store by `just card header`: notes go below the end marker.
//! Dosan's Oldest Chant {4}{G}
//! Sorcery
//!
//! You gain 6 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 69328aeb2609, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DosansOldestChant
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 6), draw(you(), 1)]))])
    .card();
