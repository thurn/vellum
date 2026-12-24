// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {R}{W}.
// End of the generated card header.
// Provisional (unread f79cc1de791c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Red), Term::one(ManaColor::White)],
    )])
    .card();
