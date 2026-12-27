// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Remembrance {G}
//! Sorcery
//!
//! Shuffle Serene Remembrance and up to three target cards from a single graveyard into their
//! owners' libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SereneRemembrance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).same_owner())
        .effect(&shuffle_into(
            Players::OwnerOf(Objects::And(&this(), &target())),
            Objects::And(&this(), &target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
