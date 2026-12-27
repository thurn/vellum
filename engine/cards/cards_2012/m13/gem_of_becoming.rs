// Generated from the card store by `just card header`: notes go below the end marker.
//! Gem of Becoming {3}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: Search your library for an Island card, a Swamp card, and a
//! Mountain card. Reveal those cards, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GemOfBecoming
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Search {
                player: Players::You,
                filter: Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Subtype(Subtype::Mountain),
                ]),
                count: Amount::Fixed(3),
                found: Found::OneOfEach(PutTo::Hand { reveal: true }),
            },
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
