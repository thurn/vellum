// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminated Ground {1}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a Swamp.
//! Whenever enchanted land becomes tapped, its controller loses 2 life.
// End of the generated card header.
// Provisional (unread e14b3853da68, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContaminatedGround
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
        }),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&lose_life(controller_of(that_card()), 2)),
    ])
    .card();
