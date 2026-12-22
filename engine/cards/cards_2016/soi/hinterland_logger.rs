// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinterland Logger {1}{G}
//! Creature — Human Werewolf, 2/1
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Timber Shredder
//! Creature — Werewolf, 4/2
//!
//! Trample
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Phase draft ed7b5f56dbcb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HinterlandLogger,
    PrintedShape::HinterlandLogger,
    &[
        Printed::HinterlandLogger.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::TimberShredder
            .keywords(Keywords::TRAMPLE)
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
