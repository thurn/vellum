// Generated from the card store by `just card header`: notes go below the end marker.
//! Step Right Up {3}{B}
//! Sorcery
//!
//! Open two Attractions. (Put the top two cards of your Attraction deck onto the battlefield.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StepRightUp
    .abilities(&[Ability::spell().effect(&open_attractions(you(), 2))])
    .card();
