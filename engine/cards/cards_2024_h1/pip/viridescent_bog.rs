// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridescent Bog
//! Land
//!
//! {1}, {T}: Add {B}{G}.
// End of the generated card header.
// Provisional (unread ef3bf0ab8b81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridescentBog
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Black), Term::one(ManaColor::Green)],
    )])
    .card();
