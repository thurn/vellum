// Generated from the card store by `just card header`: notes go below the end marker.
//! Civic Saber {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each of its colors.
//! Equip {1}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CivicSaber
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::ColorsOf(Objects::AttachedTo),
                &Amount::Fixed(0),
            )],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
