// Generated from the card store by `just card header`: notes go below the end marker.
//! Archivist {2}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Draw a card.
// End of the generated card header.
// Provisional (unread e279fd854f27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Archivist
    .abilities(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])
    .card();
