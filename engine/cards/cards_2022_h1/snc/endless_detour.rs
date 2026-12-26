// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Detour {G}{W}{U}
//! Instant
//!
//! The owner of target spell, nonland permanent, or card in a graveyard puts it on their choice of
//! the top or bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessDetour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellPermanentOrGraveyardCard,
            Filter::AnyOf(&[Filter::InZone(Zone::Graveyard), nonland()]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
