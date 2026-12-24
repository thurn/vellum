// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {B}{G}.
// End of the generated card header.
// Provisional (unread 88368a07733e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Black), Term::one(ManaColor::Green)],
    )])
    .card();
