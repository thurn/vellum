// Generated from the card store by `just card header`: notes go below the end marker.
//! Degavolver {1}{W}
//! Creature — Volver, 1/1
//!
//! Kicker {1}{B} and/or {R} (You may pay an additional {1}{B} and/or {R} as you cast this spell.)
//! If this creature was kicked with its {1}{B} kicker, it enters with two +1/+1 counters on it and
//! with "Pay 3 life: Regenerate this creature."
//! If this creature was kicked with its {R} kicker, it enters with a +1/+1 counter on it and with
//! first strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Degavolver
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{B}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{R}"),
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
            Keywords::FIRST_STRIKE,
        ))
        .only_if(&Condition::Paid(CastingKind::SecondKicker)),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[CostPart::Life(3)])).effect(&regenerate(this()))])
    .card();
