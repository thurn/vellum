// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {R}{G}.
// End of the generated card header.
// Provisional (unread c4a65b44d807, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Red), Term::one(ManaColor::Green)],
    )])
    .card();
