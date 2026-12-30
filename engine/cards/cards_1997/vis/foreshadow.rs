// Generated from the card store by `just card header`: notes go below the end marker.
//! Foreshadow {1}{U}
//! Instant
//!
//! Choose a card name, then target opponent mills a card. If a card with the chosen name was milled
//! this way, you draw a card.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Foreshadow
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::CardName),
                mill(target_player(), 1),
                if_then(
                    Condition::HasChosenName(Objects::Those),
                    &draw(you(), 1),
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
