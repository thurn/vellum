// Generated from the card store by `just card header`: notes go below the end marker.
//! Burnout {1}{R}
//! Instant
//!
//! Counter target instant spell if it's blue.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 5afb15099f30, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Burnout
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::INSTANT),
            ))
            .effect(&sequence(&[
                if_then(
                    Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Colors(Colors::BLUE),
                    ),
                    &counter(target()),
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
