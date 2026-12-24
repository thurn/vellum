// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Gearhulk {1}{W}{W}{U}{U}
//! Artifact Creature — Construct, 2/5
//!
//! Double strike
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, for each opponent, put up to one target nonland permanent that player
//! controls into its owner's library third from the top.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideGearhulk
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::prowess(),
        when_enters(&put_into_library(target(), LibraryPosition::FromTop(3)))
            .target(&TargetSpec::permanent(nonland()).for_each_opponent()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
