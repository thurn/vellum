// Generated from the card store by `just card header`: notes go below the end marker.
//! Alloy Golem {6}
//! Artifact Creature — Golem, 4/4
//!
//! As this creature enters, choose a color.
//! This creature is the chosen color. (It's still an artifact.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlloyGolem
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
        }),
    ])
    .card();
