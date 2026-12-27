// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Purge {2}{W}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a permanent.
//! Exile target artifact, creature, or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicPurge
    .additional_cost(&[CostPart::sacrifice(Filter::Any)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
