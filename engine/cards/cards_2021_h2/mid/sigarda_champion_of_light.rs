// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda, Champion of Light {1}{G}{W}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flying, trample
//! Humans you control get +1/+1.
//! Coven — Whenever Sigarda attacks, if you control three or more creatures with different powers,
//! look at the top five cards of your library. You may reveal a Human creature card from among them
//! and put it into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread c43a7ab733ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardaChampionOfLight
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Human),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .effect(&dig(
                you(),
                5,
                Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Human),
                ]))),
                LibraryOrder::Random,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
