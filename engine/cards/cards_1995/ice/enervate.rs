// Generated from the card store by `just card header`: notes go below the end marker.
//! Enervate {1}{U}
//! Instant
//!
//! Tap target artifact, creature, or land.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread adb0dd8c0469, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Enervate
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&sequence(&[Effect::Tap(target()), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
