// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ring Goes South {3}{G}
//! Sorcery
//!
//! The Ring tempts you. Then reveal cards from the top of your library until you reveal X land
//! cards, where X is the number of legendary creatures you control. Put those land cards onto the
//! battlefield tapped and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of legendary creatures you control."
const LEGENDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::TheRingGoesSouth
    .abilities(&[Ability::spell().effect(&sequence(&[
        ring_tempts(you()),
        Effect::RevealUntilCounted {
            player: you(),
            filter: Filter::Types(Types::LAND),
            count: LEGENDS,
            then: &Revealed::new(
                PutTo::Battlefield { tapped: true },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        },
    ]))])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
