// Generated from the card store by `just card header`: notes go below the end marker.
//! Coiling Woodworm {2}{G}
//! Creature — Insect Worm, */1
//!
//! Coiling Woodworm's power is equal to the number of Forests on the battlefield.
// End of the generated card header.
// Provisional (unread ad5e92bc4c30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoilingWoodworm
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::Subtype(
            Subtype::Forest,
        ))))],
    })])
    .card();
