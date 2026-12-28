// Generated from the card store by `just card header`: notes go below the end marker.
//! Transguild Courier {4}
//! Artifact Creature — Golem, 3/3
//!
//! Transguild Courier is all colors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransguildCourier
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetColors(Colors::ALL)],
    })])
    .card();
