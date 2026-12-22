// Generated from the card store by `just card header`: notes go below the end marker.
//! Grizzled Outcasts {4}{G}
//! Creature — Human Werewolf, 4/4
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Krallenhorde Wantons
//! Creature — Werewolf, 7/7
//!
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Phase draft 08cd83d28e21: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GrizzledOutcasts,
    PrintedShape::GrizzledOutcasts,
    &[
        Printed::GrizzledOutcasts.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::KrallenhordeWantons.abilities(&[Ability::triggered(&Trigger::step(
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
