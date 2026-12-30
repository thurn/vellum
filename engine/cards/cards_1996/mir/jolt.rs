// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolt {2}{U}
//! Instant
//!
//! You may tap or untap target artifact, creature, or land.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jolt
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ])))
            .effect(&sequence(&[
                may(
                    you(),
                    &if_else(
                        Condition::Is(target(), Filter::Tapped),
                        &Effect::Untap(target()),
                        &Effect::Tap(target()),
                    ),
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
