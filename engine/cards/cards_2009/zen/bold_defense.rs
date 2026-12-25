// Generated from the card store by `just card header`: notes go below the end marker.
//! Bold Defense {2}{W}
//! Instant
//!
//! Kicker {3}{W} (You may pay an additional {3}{W} as you cast this spell.)
//! Creatures you control get +1/+1 until end of turn. If this spell was kicked, instead creatures
//! you control get +2/+2 and gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread c268ed47ac99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoldDefense
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
