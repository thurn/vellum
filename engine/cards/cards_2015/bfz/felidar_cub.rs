// Generated from the card store by `just card header`: notes go below the end marker.
//! Felidar Cub {1}{W}
//! Creature — Cat Beast, 2/2
//!
//! Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 32fd85c8dc6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelidarCub
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
