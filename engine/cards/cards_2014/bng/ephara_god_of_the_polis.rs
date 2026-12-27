// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephara, God of the Polis {2}{W}{U}
//! Legendary Enchantment Creature — God, 6/5
//!
//! Indestructible
//! As long as your devotion to white and blue is less than seven, Ephara isn't a creature.
//! At the beginning of each upkeep, if you had another creature enter the battlefield under your
//! control last turn, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpharaGodOfThePolis
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        not_creature_below_devotion(Colors::WHITE.union(Colors::BLUE), 7),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::EnteredLastTurnUnder {
                players: Players::You,
                filter: &Filter::Types(Types::CREATURE),
                another: true,
            })
            .effect(&draw(you(), 1)),
    ])
    .card();
