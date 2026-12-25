// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Ironsmith {1}{R}
//! Creature — Human Werewolf, 1/1
//!
//! First strike
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Ironfang
//! Creature — Werewolf, 3/1
//!
//! First strike
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread afeb97aa7722, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VillageIronsmith,
    PrintedShape::VillageIronsmith,
    &[
        Printed::VillageIronsmith
            .keywords(Keywords::FIRST_STRIKE)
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
        Printed::Ironfang
            .keywords(Keywords::FIRST_STRIKE)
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
