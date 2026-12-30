// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiller Engine {2}
//! Artifact Creature — Construct, 1/3
//!
//! Whenever a land you control enters tapped, choose one —
//! • Untap that land.
//! • Tap target nonland permanent an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LAND_ENTERS_TAPPED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Tapped,
        yours(),
    ])),
);

static MODAL: Modal = Modal::choose(
    ModeCount::exactly(1),
    &[
        Mode::new(&Effect::Untap(that_card()), &[]),
        Mode::new(
            &Effect::Tap(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]))],
        ),
    ],
);

pub static CARD: CardDef = Printed::TillerEngine
    .abilities(&[Ability::triggered(&YOUR_LAND_ENTERS_TAPPED).choosing(&MODAL)])
    .card();
