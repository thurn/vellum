// Generated from the card store by `just card header`: notes go below the end marker.
//! Vayne's Treachery {1}{B}
//! Instant
//!
//! Kicker—Sacrifice an artifact or creature. (You may sacrifice an artifact or creature in addition
//! to any other costs as you cast this spell.)
//! Target creature gets -2/-2 until end of turn. If this spell was kicked, that creature gets -6/-6
//! until end of turn instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaynesTreachery
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT.union(Types::CREATURE),
        ))],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                target(),
                &[Modification::ModifyPt(-6, -6)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
