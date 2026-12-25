// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan of Eternal Fire {5}{R}
//! Creature — Giant, 5/6
//!
//! Each Human creature you control has "{R}, {T}: This creature deals 1 damage to any target."
// End of the generated card header.
// Provisional (unread b0dae3c7213b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitanOfEternalFire
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Human),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
