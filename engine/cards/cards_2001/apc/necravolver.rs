// Generated from the card store by `just card header`: notes go below the end marker.
//! Necravolver {2}{B}
//! Creature — Volver, 2/2
//!
//! Kicker {1}{G} and/or {W} (You may pay an additional {1}{G} and/or {W} as you cast this spell.)
//! If this creature was kicked with its {1}{G} kicker, it enters with two +1/+1 counters on it and
//! with trample.
//! If this creature was kicked with its {W} kicker, it enters with a +1/+1 counter on it and with
//! "Whenever this creature deals damage, you gain that much life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIRST: Condition = Condition::Paid(CastingKind::Kicker);

pub static CARD: CardDef = Printed::Necravolver
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{G}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{W}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters_and(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
            Keywords::TRAMPLE,
        ))
        .only_if(&FIRST),
        Ability::replacing(&Replacement::enters_with_counters_and_ability(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
            0,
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
