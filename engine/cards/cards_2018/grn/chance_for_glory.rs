// Generated from the card store by `just card header`: notes go below the end marker.
//! Chance for Glory {1}{R}{W}
//! Instant
//!
//! Creatures you control gain indestructible. Take an extra turn after this one. At the beginning
//! of that turn's end step, you lose the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ChanceForGlory
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::Indefinite,
            ),
            extra_turn_with_trigger(you(), 1),
        ])),
        Ability::triggered(&Trigger::during_extra_turn(TurnStep::End)).effect(&lose_game(you())),
    ])
    .card();
