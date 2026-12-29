// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Engineering {3}{G}
//! Sorcery
//!
//! Sacrifice two lands. Search your library for four basic land cards, put them onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarEngineering
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::LAND), 2),
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(4),
            found: Found::OntoBattlefieldTapped,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
