// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkform Harvester {3}
//! Artifact Creature — Shapeshifter, 2/3
//!
//! Changeling (This card is every creature type.)
//! Reach
//! {2}: Put target card from your graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkformHarvester
    .keywords(Keywords::CHANGELING.union(Keywords::REACH))
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
