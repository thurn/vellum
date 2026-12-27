// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Hunt {3}{G}
//! Sorcery
//!
//! Reveal the top three cards of your library. Put all creature cards revealed this way into your
//! hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastHunt
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(3),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: false,
            filter: Filter::Types(Types::CREATURE),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
