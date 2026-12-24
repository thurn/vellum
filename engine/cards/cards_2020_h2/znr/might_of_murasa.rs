// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of Murasa {1}{G}
//! Instant
//!
//! Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
//! Target creature gets +3/+3 until end of turn. If this spell was kicked, that creature gets +5/+5
//! until end of turn instead.
// End of the generated card header.
// Provisional (unread 4576b0ff8637, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfMurasa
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
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
