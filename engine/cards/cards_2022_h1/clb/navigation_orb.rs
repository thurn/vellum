// Generated from the card store by `just card header`: notes go below the end marker.
//! Navigation Orb {3}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards and/or
//! Gate cards, reveal those cards, put one onto the battlefield tapped and the other into your
//! hand, then shuffle.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NavigationOrb
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Search {
                player: Players::You,
                filter: Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Filter::Subtype(Subtype::Gate),
                ]),
                count: Amount::Fixed(2),
                found: Found::Split {
                    first: PutTo::Battlefield { tapped: true },
                    rest: PutTo::Hand { reveal: true },
                },
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
