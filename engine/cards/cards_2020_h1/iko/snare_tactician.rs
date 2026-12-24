// Generated from the card store by `just card header`: notes go below the end marker.
//! Snare Tactician {2}{W}
//! Creature — Human Soldier, 2/3
//!
//! Whenever you cycle a card, tap target creature an opponent controls.
// End of the generated card header.
// Provisional (unread 78f11c394205, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnareTactician
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))
    .effect(&Effect::Tap(target()))])
    .card();
