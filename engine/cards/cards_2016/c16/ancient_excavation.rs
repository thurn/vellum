// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Excavation {2}{U}{B}
//! Instant
//!
//! Draw cards equal to the number of cards in your hand, then discard a card for each card drawn
//! this way.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientExcavation
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Discard {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
