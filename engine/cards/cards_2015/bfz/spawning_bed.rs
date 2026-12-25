// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawning Bed
//! Land
//!
//! {T}: Add {C}.
//! {6}, {T}, Sacrifice this land: Create three 1/1 colorless Eldrazi Scion creature tokens. They
//! have "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 8aab9e2d14a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::SpawningBed
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &ELDRAZI_SCION, 3)),
    ])
    .card()
    .creating(&[&ELDRAZI_SCION]);
