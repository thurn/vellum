// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple Bell {3}
//! Artifact
//!
//! {T}: Each player draws a card.
// End of the generated card header.
// Provisional (unread 3e7d6d989b3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleBell
    .abilities(&[Ability::activated(Cost::TAP).effect(&draw(each_player(), 1))])
    .card();
