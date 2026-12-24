// Generated from the card store by `just card header`: notes go below the end marker.
//! Ronom Unicorn {1}{W}
//! Creature — Unicorn, 2/2
//!
//! Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 3fa7c5342dda, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RonomUnicorn
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
