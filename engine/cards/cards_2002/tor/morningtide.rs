// Generated from the card store by `just card header`: notes go below the end marker.
//! Morningtide {1}{W}
//! Sorcery
//!
//! Exile all graveyards.
// End of the generated card header.
// Provisional (unread 072e39d62c25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Morningtide
    .abilities(&[Ability::spell().effect(&exile(Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::Any,
    }))])
    .card();
