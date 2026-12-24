// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoot the Sheriff {1}{B}
//! Instant
//!
//! Destroy target non-outlaw creature. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are
//! outlaws. Everyone else is fair game.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShootTheSheriff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::OUTLAW),
        ])))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
