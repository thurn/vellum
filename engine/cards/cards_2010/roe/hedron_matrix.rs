// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Matrix {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +X/+X, where X is its mana value.
//! Equip {4}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VALUE: Amount = Amount::ManaValue(Objects::Those);
pub static CARD: CardDef = Printed::HedronMatrix
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(&VALUE, &VALUE, PtSigns::Plus)],
        })
        .where_x(),
        Ability::equip(mana("{4}")),
    ])
    .card();
