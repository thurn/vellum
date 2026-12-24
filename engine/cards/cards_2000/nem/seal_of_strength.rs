// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Strength {G}
//! Enchantment
//!
//! Sacrifice this enchantment: Target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread bd09030668c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfStrength
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
