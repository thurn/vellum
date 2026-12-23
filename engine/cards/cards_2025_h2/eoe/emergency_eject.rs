// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Eject {2}{W}
//! Instant
//!
//! Destroy target nonland permanent. Its controller creates a Lander token. (It's an artifact with
//! "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::EmergencyEject
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(its_controller(), &LANDER, 1),
        ]))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
