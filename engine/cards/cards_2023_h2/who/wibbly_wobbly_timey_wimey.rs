// Generated from the card store by `just card header`: notes go below the end marker.
//! Wibbly-wobbly, Timey-wimey {1}{U}
//! Sorcery
//!
//! Time travel. (For each suspended card you own and each permanent you control with a time counter
//! on it, you may add or remove a time counter.)
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WibblyWobblyTimeyWimey
    .abilities(&[Ability::spell().effect(&sequence(&[time_travel(), draw(you(), 1)]))])
    .card();
