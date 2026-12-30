// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum, Obsessed Stalker {1}{B}
//! Legendary Creature — Halfling Horror, 1/1
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! At the beginning of your end step, each opponent dealt combat damage this game by a creature
//! named Gollum, Obsessed Stalker loses life equal to the amount of life you gained this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent dealt combat damage this game by a creature named Gollum, Obsessed Stalker."
const VICTIMS: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Compare(
        Amount::Tally(
            Players::You,
            Tally::CombatVictimsByName(&Card::GollumObsessedStalker),
            Span::ThisGame,
        ),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

pub static CARD: CardDef = Printed::GollumObsessedStalker
    .keywords(Keywords::SKULK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::LoseLife {
            player: VICTIMS,
            amount: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
        }),
    ])
    .card();
