// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Naturalists {4}{G}
//! Creature — Dryad, 4/4
//!
//! When this creature enters, you may destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConclaveNaturalists
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
