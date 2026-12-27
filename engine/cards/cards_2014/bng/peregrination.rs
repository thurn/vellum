// Generated from the card store by `just card header`: notes go below the end marker.
//! Peregrination {3}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards, reveal those cards, and put one onto the
//! battlefield tapped and the other into your hand. Shuffle, then scry 1. (Look at the top card of
//! your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Peregrination
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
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
        scry(you(), 1),
    ]))])
    .wordings(&[Wording::of(0)
        .says_shuffle_apart()
        .joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
