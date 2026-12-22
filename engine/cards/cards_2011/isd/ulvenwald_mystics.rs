// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Mystics {2}{G}{G}
//! Creature — Human Shaman Werewolf, 3/3
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Ulvenwald Primordials
//! Creature — Werewolf, 5/5
//!
//! {G}: Regenerate this creature.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Phase draft 076f26cbba19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::UlvenwaldMystics,
    PrintedShape::UlvenwaldMystics,
    &[
        Printed::UlvenwaldMystics.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::UlvenwaldPrimordials.abilities(&[
            Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this())),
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
