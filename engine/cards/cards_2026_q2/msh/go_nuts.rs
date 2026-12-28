// Generated from the card store by `just card header`: notes go below the end marker.
//! Go Nuts! {G}
//! Sorcery
//!
//! Teamwork 3 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 3 or more.)
//! Choose one. If this spell was cast using teamwork, choose both instead.
//! • Put a +1/+1 counter on target creature.
//! • Target creature you control fights target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoNuts
    .abilities(&[Ability::modal(&Modal::both_if_teamwork(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 1),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &fight(target(), nth_target(1)),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ],
        ),
    ]))])
    .casting(&[CastingOption::Teamwork(3)])
    .card();
