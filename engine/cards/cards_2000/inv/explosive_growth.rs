// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Growth {G}
//! Instant
//!
//! Kicker {5} (You may pay an additional {5} as you cast this spell.)
//! Target creature gets +2/+2 until end of turn. If this spell was kicked, that creature gets +5/+5
//! until end of turn instead.
// End of the generated card header.
// Provisional (unread 2f6646733adb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                target(),
                &[Modification::ModifyPt(5, 5)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
