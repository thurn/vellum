// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Night {2}{G}
//! Instant
//!
//! Kicker {B} (You may pay an additional {B} as you cast this spell.)
//! Creatures you control get +1/+1 until end of turn. If this spell was kicked, Zombie creatures
//! you control get an additional +2/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfNight
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
