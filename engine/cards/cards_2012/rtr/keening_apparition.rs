// Generated from the card store by `just card header`: notes go below the end marker.
//! Keening Apparition {1}{W}
//! Creature — Spirit, 2/2
//!
//! Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 7a2037cdea0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeningApparition
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
