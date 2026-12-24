// Generated from the card store by `just card header`: notes go below the end marker.
//! Expel the Unworthy {1}{W}
//! Sorcery
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! Choose target creature with mana value 3 or less. If this spell was kicked, instead choose
//! target creature. Exile the chosen creature, then its controller gains life equal to its mana
//! value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpelTheUnworthy
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), mana_value_at_most(3)]))
                .unless_paid(CastingKind::Kicker),
            TargetSpec::creature().if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &sequence(&[
                exile(nth_target(1)),
                Effect::GainLife {
                    player: controller_of(nth_target(1)),
                    amount: Amount::ManaValue(nth_target(1)),
                },
            ]),
            &sequence(&[
                exile(target()),
                Effect::GainLife {
                    player: controller_of(target()),
                    amount: Amount::ManaValue(target()),
                },
            ]),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
