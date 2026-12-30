// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridian Maelstrom {W}{U}{B}{R}{G}
//! Sorcery
//!
//! Destroy each creature that isn't all colors.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridianMaelstrom
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::ColorCount(5)),
    ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
