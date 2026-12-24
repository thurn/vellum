// Generated from the card store by `just card header`: notes go below the end marker.
//! Marble Chalice {2}{W}
//! Artifact
//!
//! {T}: You gain 1 life.
// End of the generated card header.
// Provisional (unread c7dc98324663, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarbleChalice
    .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])
    .card();
