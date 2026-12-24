// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Hellkite {2}{R}{R}
//! Creature — Dragon, 4/5
//!
//! Flying
//! When this creature enters, destroy target nonbasic land an opponent controls. Its controller
//! searches their library for a basic land card, puts it onto the battlefield tapped with a stun
//! counter on it, then shuffles. (If a permanent with a stun counter would become untapped, remove
//! one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::MagmaticHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        destroy(target()),
        search(
            its_controller(),
            BASIC_LAND,
            Found::TappedWithCounters {
                kind: CounterKind::Stun,
                count: 1,
            },
        ),
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[
        nonbasic_land(),
        Filter::Whose(&Players::EachOpponent),
    ])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
