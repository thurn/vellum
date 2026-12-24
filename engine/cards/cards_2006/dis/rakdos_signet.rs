// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {B}{R}.
// End of the generated card header.
// Provisional (unread 88f3225a88e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Black), Term::one(ManaColor::Red)],
    )])
    .card();
