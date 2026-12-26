// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Thought-Thief {U}{B}
//! Creature — Human Rogue, 1/3
//!
//! Flash
//! Flying
//! As long as an opponent has eight or more cards in their graveyard, Rogues you control get +1/+0.
//! Whenever one or more Rogues you control attack, each opponent mills two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoaringThoughtThief
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Rogue),
            ])),
            condition: Some(Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&graveyard_of(&Players::You)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(8),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Rogue),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&mill(each_opponent(), 2)),
    ])
    .card();
