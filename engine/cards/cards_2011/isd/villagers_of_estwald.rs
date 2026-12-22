// Generated from the card store by `just card header`: notes go below the end marker.
//! Villagers of Estwald {2}{G}
//! Creature — Human Werewolf, 2/3
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Howlpack of Estwald
//! Creature — Werewolf, 4/6
//!
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Phase draft 948b8e2b0e3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VillagersOfEstwald,
    PrintedShape::VillagersOfEstwald,
    &[
        Printed::VillagersOfEstwald.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::HowlpackOfEstwald.abilities(&[Ability::triggered(&Trigger::step(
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
