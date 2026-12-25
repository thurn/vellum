// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare of Cultivation {1}{G}{G}
//! Sorcery
//!
//! You may sacrifice a nontoken green creature rather than pay this spell's mana cost.
//! Search your library for up to two basic land cards, reveal those cards, put one onto the
//! battlefield tapped and the other into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlareOfCultivation
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(2),
        found: Found::Split {
            first: PutTo::Battlefield { tapped: true },
            rest: PutTo::Hand { reveal: true },
        },
    })])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::All(&[
            creature(),
            nontoken(),
            Filter::Colors(Colors::GREEN),
        ]))],
    }])
    .card();
