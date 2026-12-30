// Generated from the card store by `just card header`: notes go below the end marker.
//! Anavolver {3}{G}
//! Creature — Volver, 3/3
//!
//! Kicker {1}{U} and/or {B} (You may pay an additional {1}{U} and/or {B} as you cast this spell.)
//! If this creature was kicked with its {1}{U} kicker, it enters with two +1/+1 counters on it and
//! with flying.
//! If this creature was kicked with its {B} kicker, it enters with a +1/+1 counter on it and with
//! "Pay 3 life: Regenerate this creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anavolver
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{U}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{B}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters_and(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
            Keywords::FLYING,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::replacing(&Replacement::enters_with_counters_and_ability(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
            0,
        ))
        .only_if(&Condition::Paid(CastingKind::SecondKicker)),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[CostPart::Life(3)])).effect(&regenerate(this()))])
    .card();
