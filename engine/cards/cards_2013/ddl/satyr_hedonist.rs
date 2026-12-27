// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Hedonist {1}{G}
//! Creature — Satyr, 2/1
//!
//! {R}, Sacrifice this creature: Add {R}{R}{R}.
// End of the generated card header.
// Provisional (unread 2e9a596eb11f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrHedonist
    .abilities(&[Ability::mana(
        Cost::of(mana("{R}"), &[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 3),
    )])
    .card();
