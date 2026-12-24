// Generated from the card store by `just card header`: notes go below the end marker.
//! United Battlefront {3}{W}
//! Sorcery
//!
//! Look at the top seven cards of your library. Put up to two noncreature, nonland permanent cards
//! with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnitedBattlefront
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        7,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
                mana_value_at_most(3),
            ]),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
