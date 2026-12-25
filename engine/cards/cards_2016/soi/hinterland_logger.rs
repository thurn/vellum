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
// Provisional (unread ed7b5f56dbcb, rulings, ui): `just set debt` says what is left to settle.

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
