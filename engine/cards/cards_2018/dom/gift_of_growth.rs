// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Growth {1}{G}
//! Instant
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Untap target creature. It gets +2/+2 until end of turn. If this spell was kicked, that creature
//! gets +4/+4 until end of turn instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            if_else(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    target(),
                    &[Modification::ModifyPt(4, 4)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
