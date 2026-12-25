// Generated from the card store by `just card header`: notes go below the end marker.
//! Birthing Pod {3}{G/P}
//! Artifact
//!
//! ({G/P} can be paid with either {G} or 2 life.)
//! {1}{G/P}, {T}, Sacrifice a creature: Search your library for a creature card with mana value
//! equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then
//! shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread fbf960158115, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BirthingPod
    .abilities(&[Ability::activated(Cost::of(
        mana("{G/P}{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .as_a_sorcery()
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Plus(
                    1,
                    &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
                )),
            ),
        ]),
        Found::ThatCardOntoBattlefield,
    ))])
    .card();
