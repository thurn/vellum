// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaplain's Blessing {W}
//! Sorcery
//!
//! You gain 5 life.
// End of the generated card header.
// Provisional (unread 0d08ab85545a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaplainsBlessing
    .abilities(&[Ability::spell().effect(&gain_life(you(), 5))])
    .card();
