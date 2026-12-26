// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodchief's Thirst {B}
//! Sorcery
//!
//! Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
//! Destroy target creature or planeswalker with mana value 2 or less. If this spell was kicked,
//! instead destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = Printed::BloodchiefsThirst
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                CREATURE_OR_PLANESWALKER,
                mana_value_at_most(2),
            ]))
            .unless_paid(CastingKind::Kicker),
            TargetSpec::permanent(CREATURE_OR_PLANESWALKER).if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &destroy(nth_target(1)),
            &destroy(target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
