// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Growth {1}{G}
//! Instant
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Target creature gets +3/+3 until end of turn. If this spell was kicked, instead that creature
//! gets +4/+4 and gains trample and haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                target(),
                &[
                    Modification::ModifyPt(4, 4),
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                ],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
