// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Imperiosaur {1}{G}{G}
//! Creature — Dinosaur, 5/4
//!
//! Other Dinosaurs you control get +1/+1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalImperiosaur
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Dinosaur),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
