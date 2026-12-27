// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter Pact {0}
//! Instant
//!
//! Destroy target nonblack creature.
//! At the beginning of your next upkeep, pay {2}{B}. If you don't, you lose the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SlaughterPact
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&sequence(&[destroy(target()), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&unless_pays(&lose_game(you()), you(), mana("{2}{B}"))),
    ])
    .card();
