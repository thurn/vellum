// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatstaf Shepherd {1}{G}
//! Creature — Human Werewolf, 2/2
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Gatstaf Howler
//! Creature — Werewolf, 3/3
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 99dd20232676, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GatstafShepherd,
    PrintedShape::GatstafShepherd,
    &[
        Printed::GatstafShepherd.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::GatstafHowler
            .keywords(Keywords::INTIMIDATE)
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
