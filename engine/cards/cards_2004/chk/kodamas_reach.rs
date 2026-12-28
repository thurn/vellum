// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama's Reach {2}{G}
//! Sorcery — Arcane
//!
//! Search your library for up to two basic land cards, reveal those cards, put one onto the
//! battlefield tapped and the other into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KodamasReach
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
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
