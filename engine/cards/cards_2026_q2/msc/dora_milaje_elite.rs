// Generated from the card store by `just card header`: notes go below the end marker.
//! Dora Milaje Elite {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! First strike
//! When this creature enters, if an opponent controls more lands than you, create a tapped
//! Vibranium token. (It's an artifact with indestructible and "{T}: Add {C}. This mana can't be
//! spent to cast a nonartifact spell.")
//! Sacrifice this creature: Legendary permanents you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 269f330ee2bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::VIBRANIUM;

pub static CARD: CardDef = Printed::DoraMilajeElite
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ))
            .effect(&create_tapped_tokens(you(), &VIBRANIUM, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&VIBRANIUM]);
