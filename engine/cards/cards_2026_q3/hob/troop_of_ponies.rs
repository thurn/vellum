// Generated from the card store by `just card header`: notes go below the end marker.
//! Troop of Ponies {2}
//! Creature — Horse, 2/1
//!
//! {2}, {T}, Sacrifice this creature: Search your library for up to two basic land cards, reveal
//! them, put one onto the battlefield tapped and the other into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TroopOfPonies
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Search {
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
            },
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
