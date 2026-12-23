// Generated from the card store by `just card header`: notes go below the end marker.
//! Aettir and Priwen {6}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has base power and toughness X/X, where X is your life total.
//! Equip {5}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AettirAndPriwen
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetBasePt(
                &Amount::Life(Players::You),
                &Amount::Life(Players::You),
            )],
        }),
        Ability::equip(mana("{5}")),
    ])
    .card();
