// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbral Mantle {3}
//! Artifact — Equipment
//!
//! Equipped creature has "{3}, {Q}: This creature gets +2/+2 until end of turn." ({Q} is the untap
//! symbol.)
//! Equip {0}
// End of the generated card header.
// Provisional (unread 0c5e9b86b8d4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UmbralMantle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(ManaCost::NONE),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::UNTAP])).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
