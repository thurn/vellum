// Generated from the card store by `just card header`: notes go below the end marker.
//! Protean Hulk {5}{G}{G}
//! Creature — Beast, 6/6
//!
//! When this creature dies, search your library for any number of creature cards with total mana
//! value 6 or less, put them onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProteanHulk
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&Effect::Search {
            player: you(),
            filter: Filter::Types(Types::CREATURE),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefieldUpToTotal {
                stat: Stat::ManaValue,
                total: 6,
            },
        })],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
