// Generated from the card store by `just card header`: notes go below the end marker.
//! Special Move {2}{R}
//! Instant
//!
//! Choose two —
//! • Jump Kick — Destroy target artifact.
//! • Dash Attack — Put two +1/+1 counters on target attacking or blocking creature you control.
//! • Foot Toss — Target creature you control deals damage equal to its power to any other target.
//! Then sacrifice it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static MODES: Modal = Modal::choose(
    ModeCount::exactly(2),
    &[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        ),
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]))],
        ),
        Mode::new(
            &sequence(&[
                damage_from(
                    target(),
                    &Recipients::target(SpecIx::new(1)),
                    Amount::Power(target()),
                ),
                sacrifice(target()),
            ]),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::any_target().distinct(),
            ],
        ),
    ],
);

pub static CARD: CardDef = Printed::SpecialMove
    .abilities(&[Ability::modal(&MODES)])
    .card();
