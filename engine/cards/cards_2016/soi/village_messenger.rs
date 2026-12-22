// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Messenger {R}
//! Creature — Human Werewolf, 1/1
//!
//! Haste
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Moonrise Intruder
//! Creature — Werewolf, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Phase draft d1cded601a70: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VillageMessenger,
    PrintedShape::VillageMessenger,
    &[
        Printed::VillageMessenger
            .keywords(Keywords::HASTE)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::EachPlayer,
            ))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&transform(this()))]),
        Printed::MoonriseIntruder
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::EachPlayer,
            ))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachPlayer,
                    &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&transform(this()))]),
    ],
);
