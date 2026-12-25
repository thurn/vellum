// Generated from the card store by `just card header`: notes go below the end marker.
//! Structural Distortion {3}{R}
//! Sorcery
//!
//! Exile target artifact or land. Structural Distortion deals 2 damage to that permanent's
//! controller.
// End of the generated card header.
// Provisional (unread 7aa34181cf29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StructuralDistortion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
