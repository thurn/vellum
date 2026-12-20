// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Mender {5}{W}
//! Creature — Elephant Cleric, 3/3
//!
//! {W}, {T}: Regenerate target artifact.
// End of the generated card header.

use crate::prelude::*;

/// Implemented so generated scenarios show a regeneration ability shielding its target rather
/// than its source.
pub static CARD: CardDef = Printed::LoxodonMender
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&regenerate(target()))],
    )
    .card();
