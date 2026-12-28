// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Open {1}{R}
//! Instant
//!
//! Turn target face-down creature an opponent controls face up.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakOpen
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::FaceDown,
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&Effect::TurnFaceUp(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Break Open turns an opposing face-down creature face up")
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::BreakOpen])
                .permanents(P1, &[Permanent::new(Prop::Vanilla).face_down()])
                .actions(&[
                    ME.casts(Card::BreakOpen),
                    Resolve,
                    THEM.face_down(Prop::Vanilla, 0),
                    THEM.controls(Prop::Vanilla, 1),
                ]),
        ];
}
