// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Maneuver {1}{W}
//! Instant
//!
//! Prevent the next 2 damage that would be dealt to any target this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SwiftManeuver
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                prevent_next_damage(Recipients::target(SpecIx::new(0)), 2),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
