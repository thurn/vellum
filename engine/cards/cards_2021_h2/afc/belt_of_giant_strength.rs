// Generated from the card store by `just card header`: notes go below the end marker.
//! Belt of Giant Strength {1}{G}
//! Artifact — Equipment
//!
//! Equipped creature has base power and toughness 10/10.
//! Equip {10}. This ability costs {X} less to activate, where X is the power of the creature it
//! targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeltOfGiantStrength
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(10),
                &Amount::Fixed(10),
            )],
        }),
        Ability::equip(mana("{10}")).costs_less_by(&Amount::Power(target())),
    ])
    .card();
