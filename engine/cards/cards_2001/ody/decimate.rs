// Generated from the card store by `just card header`: notes go below the end marker.
//! Decimate {2}{R}{G}
//! Sorcery
//!
//! Destroy target artifact, target creature, target enchantment, and target land. (You can't cast
//! this spell unless you have legal choices for all its targets.)
// End of the generated card header.
// Provisional (unread c7326ef4cfa4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Decimate
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT)),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&destroy(Objects::And(
            &target(),
            &Objects::And(
                &nth_target(1),
                &Objects::And(&nth_target(2), &nth_target(3)),
            ),
        )))])
    .card();
