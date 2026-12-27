// Generated from the card store by `just card header`: notes go below the end marker.
//! Kruin Outlaw {1}{R}{R}
//! Creature — Human Rogue Werewolf, 2/2
//!
//! First strike
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Terror of Kruin Pass
//! Creature — Werewolf, 3/3
//!
//! Double strike
//! Werewolves you control have menace. (A creature with menace can't be blocked except by two or
//! more creatures.)
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 580ab4669210, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KruinOutlaw,
    PrintedShape::KruinOutlaw,
    &[
        Printed::KruinOutlaw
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
        Printed::TerrorOfKruinPass
            .keywords(Keywords::DOUBLE_STRIKE)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Subtype(Subtype::Werewolf),
                    ])),
                    condition: None,
                    modifications: &[Modification::AddKeywords(Keywords::MENACE)],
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
