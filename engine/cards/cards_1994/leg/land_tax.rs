// Generated from the card store by `just card header`: notes go below the end marker.
//! Land Tax {W}
//! Enchantment
//!
//! At the beginning of your upkeep, if an opponent controls more lands than you, you may search
//! your library for up to three basic land cards, reveal them, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread f5f994e4c2da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LandTax
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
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
            .effect(&may(
                you(),
                &Effect::Search {
                    player: Players::You,
                    filter: Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    count: Amount::Fixed(3),
                    found: Found::RevealToHand,
                },
            )),
    ])
    .card();
