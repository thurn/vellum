// Generated from the card store by `just card header`: notes go below the end marker.
//! Neheb, the Eternal {3}{R}{R}
//! Legendary Creature — Zombie Minotaur Warrior, 4/6
//!
//! Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
//! At the beginning of each of your postcombat main phases, add {R} for each 1 life your opponents
//! have lost this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NehebTheEternal
    .abilities(&[
        Ability::afflict(3),
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You)).effect(
            &add_mana_of_kind(
                you(),
                ManaColor::Red,
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
            ),
        ),
    ])
    .card();
