// Generated from the card store by `just card header`: notes go below the end marker.
//! Basal Thrull {B}{B}
//! Creature — Thrull, 1/2
//!
//! {T}, Sacrifice this creature: Add {B}{B}.
// End of the generated card header.
// Provisional (unread 55cf75553129, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasalThrull
    .abilities(&[Ability::mana(
        tap_and_sacrifice(),
        ManaSet::of(ManaColor::Black, 2),
    )])
    .card();
