// Generated from the card store by `just card header`: notes go below the end marker.
//! Infuse {2}{U}
//! Instant
//!
//! Untap target artifact, creature, or land.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread d0cdbea5c806, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Infuse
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
            .effect(&sequence(&[Effect::Untap(target()), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
