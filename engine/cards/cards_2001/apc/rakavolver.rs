// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakavolver {2}{R}
//! Creature — Volver, 2/2
//!
//! Kicker {1}{W} and/or {U} (You may pay an additional {1}{W} and/or {U} as you cast this spell.)
//! If this creature was kicked with its {1}{W} kicker, it enters with two +1/+1 counters on it and
//! with "Whenever this creature deals damage, you gain that much life."
//! If this creature was kicked with its {U} kicker, it enters with a +1/+1 counter on it and with
//! flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rakavolver
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{W}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{U}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters_and_ability(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
            0,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::replacing(&Replacement::enters_with_counters_and(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
            Keywords::FLYING,
        ))
        .only_if(&Condition::Paid(CastingKind::SecondKicker)),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
