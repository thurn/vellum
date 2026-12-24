// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowblood Ridge
//! Land
//!
//! {1}, {T}: Add {B}{R}.
// End of the generated card header.
// Provisional (unread 1a65f76ef88c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowbloodRidge
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Black), Term::one(ManaColor::Red)],
    )])
    .card();
