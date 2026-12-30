// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Landslide {3}{R}
//! Sorcery
//!
//! Kicker—{2}{R}, Sacrifice a land. (You may pay {2}{R} and sacrifice a land in addition to any
//! other costs as you cast this spell.)
//! Destroy target land. If this spell was kicked, destroy another target land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenLandslide
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(land()),
            TargetSpec::permanent(land())
                .distinct()
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &destroy(nth_target(1)),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{R}"),
        min_x: 0,
        parts: &[CostPart::sacrifice(land())],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
