// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Raft-Steerer {2}{U}
//! Creature — Elf Pilot, 3/2
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • Tap target creature an opponent controls.
//! • Untap target creature you control.
// End of the generated card header.
// Provisional (unread 91d20b2bd62d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ElvenRaftSteerer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::Tap(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            ),
            Mode::new(
                &Effect::Untap(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
        ]))
        .landfall()])
    .card();
