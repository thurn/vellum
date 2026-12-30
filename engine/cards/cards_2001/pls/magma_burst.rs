// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Burst {3}{R}
//! Instant
//!
//! Kicker—Sacrifice two lands. (You may sacrifice two lands in addition to any other costs as you
//! cast this spell.)
//! Magma Burst deals 3 damage to any target. If this spell was kicked, it deals 3 damage to another
//! target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MagmaBurst
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target()
                .distinct()
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(1)),
                    amount: Amount::Fixed(3),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice_n(land(), 2)],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
