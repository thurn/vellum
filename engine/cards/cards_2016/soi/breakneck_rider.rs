// Generated from the card store by `just card header`: notes go below the end marker.
//! Breakneck Rider {1}{R}{R}
//! Creature — Human Scout Werewolf, 3/3
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Neck Breaker
//! Creature — Werewolf, 4/3
//!
//! Attacking creatures you control get +1/+0 and have trample.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread b9c6f62eed06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BreakneckRider,
    PrintedShape::BreakneckRider,
    &[
        Printed::BreakneckRider.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::NeckBreaker.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ])),
                condition: None,
                modifications: &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
            }),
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
