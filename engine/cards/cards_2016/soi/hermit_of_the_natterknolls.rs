// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermit of the Natterknolls {2}{G}
//! Creature — Human Werewolf, 2/3
//!
//! Whenever an opponent casts a spell during your turn, draw a card.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Lone Wolf of the Natterknolls
//! Creature — Werewolf, 3/5
//!
//! Whenever an opponent casts a spell during your turn, draw two cards.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 9ebe8602d811, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HermitOfTheNatterknolls,
    PrintedShape::HermitOfTheNatterknolls,
    &[
        Printed::HermitOfTheNatterknolls.abilities(&[
            Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
                .triggers_while(&Condition::TurnOf(Players::You))
                .effect(&draw(you(), 1)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::LoneWolfOfTheNatterknolls.abilities(&[
            Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
                .triggers_while(&Condition::TurnOf(Players::You))
                .effect(&draw(you(), 2)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Most(
                        Players::EachPlayer,
                        &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&transform(this())),
        ]),
    ],
);
