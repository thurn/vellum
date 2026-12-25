// Generated from the card store by `just card header`: notes go below the end marker.
//! Urgent Necropsy {2}{B}{G}
//! Instant
//!
//! As an additional cost to cast this spell, collect evidence X, where X is the total mana value of
//! the permanents this spell targets.
//! Destroy up to one target artifact, up to one target creature, up to one target enchantment, and
//! up to one target planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrgentNecropsy
    .additional_cost(&[CostPart::collect_evidence_of_targets()])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::PLANESWALKER)),
        ])
        .effect(&destroy(Objects::And(
            &target(),
            &Objects::And(
                &nth_target(1),
                &Objects::And(&nth_target(2), &nth_target(3)),
            ),
        )))])
    .card();
