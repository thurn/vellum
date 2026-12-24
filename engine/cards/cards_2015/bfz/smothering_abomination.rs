// Generated from the card store by `just card header`: notes go below the end marker.
//! Smothering Abomination {2}{B}{B}
//! Creature — Eldrazi, 4/3
//!
//! Devoid (This card has no color.)
//! Flying
//! At the beginning of your upkeep, sacrifice a creature.
//! Whenever you sacrifice a creature, draw a card.
// End of the generated card header.
// Provisional (unread 3f6972ea5a21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmotheringAbomination
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
