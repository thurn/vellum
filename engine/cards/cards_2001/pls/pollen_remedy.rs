// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollen Remedy {W}
//! Instant
//!
//! Kicker—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast
//! this spell.)
//! Prevent the next 3 damage that would be dealt this turn to any number of targets, divided as you
//! choose. If this spell was kicked, prevent the next 6 damage this way instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::PollenRemedy
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target()
                .range(0, 3)
                .unless_paid(CastingKind::Kicker),
            TargetSpec::any_target()
                .range(0, 6)
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::target(SpecIx::new(1)),
                prevention: Prevention::NextAmount(&Amount::Divided {
                    spec: SpecIx::new(1),
                    total: DividedTotal::Fixed(6),
                }),
                from: None,
                side: PreventSide::To,
                combat_only: false,
                then: None,
            }),
            &prevent_next_damage_divided(&Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Fixed(3),
            }),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(land())],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
