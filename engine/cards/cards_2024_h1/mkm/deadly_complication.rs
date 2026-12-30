// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Complication {1}{B}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Destroy target creature.
//! • Put a +1/+1 counter on target suspected creature you control. You may have it become no longer
//! suspected.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTER_AND_CLEAR: Effect = sequence(&[
    add_counters(target(), CounterKind::PlusOne, 1),
    may(
        you(),
        &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Unsuspect(
            target(),
        ))),
    ),
]);

pub static CARD: CardDef = Printed::DeadlyComplication
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(&destroy(target()), &[TargetSpec::creature()]),
            Mode::new(
                &COUNTER_AND_CLEAR,
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Suspected,
                    creature(),
                    yours(),
                ]))],
            ),
        ],
    ))])
    .card();
