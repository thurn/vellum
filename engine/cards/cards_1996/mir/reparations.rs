// Generated from the card store by `just card header`: notes go below the end marker.
//! Reparations {1}{W}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell that targets you or a creature you control, you may draw a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reparations
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Targets {
            what: &Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
                },
            ),
            only: false,
        },
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
