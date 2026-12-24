// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Elder {2}{G}
//! Creature — Insect Druid, 1/2
//!
//! {T}: Add {C}{G}.
// End of the generated card header.
// Provisional (unread f65e02c59b0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoElder
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[
            Term::of(ManaColor::Colorless, 1),
            Term::one(ManaColor::Green),
        ],
    )])
    .card();
