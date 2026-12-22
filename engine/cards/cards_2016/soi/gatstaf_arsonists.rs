// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatstaf Arsonists {4}{R}
//! Creature — Human Werewolf, 5/4
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Gatstaf Ravagers
//! Creature — Werewolf, 6/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Phase draft e4ba66b66d16: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GatstafArsonists,
    PrintedShape::GatstafArsonists,
    &[
        Printed::GatstafArsonists.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::GatstafRavagers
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
