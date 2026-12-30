// Generated from the card store by `just card header`: notes go below the end marker.
//! Prison Barricade {1}{W}
//! Creature — Wall, 1/3
//!
//! Defender (This creature can't attack.)
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! If this creature was kicked, it enters with a +1/+1 counter on it and with "This creature can
//! attack as though it didn't have defender."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrisonBarricade
    .keywords(Keywords::DEFENDER)
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters_and_ability(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
            0,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .grants(&[Ability::rule_change(&attack_despite_defender(
        Objects::This,
    ))])
    .card();
