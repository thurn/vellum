// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple Altisaur {4}{W}
//! Creature — Dinosaur, 3/4
//!
//! If a source would deal damage to another Dinosaur you control, prevent all but 1 of that damage.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleAltisaur
    .abilities(&[Ability::replacing(&Replacement::prevents_all_but(
        &DamageMatch {
            to: Some(Recipients::Permanents(Objects::Other(&permanents(
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            )))),
            ..DamageMatch::ANY
        },
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
