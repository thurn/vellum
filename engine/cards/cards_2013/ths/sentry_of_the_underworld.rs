// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentry of the Underworld {3}{W}{B}
//! Creature — Griffin Skeleton, 3/3
//!
//! Flying, vigilance
//! {W}{B}, Pay 3 life: Regenerate this creature.
// End of the generated card header.
// Phase draft aab31e18d276: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentryOfTheUnderworld
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{B}"), &[CostPart::Life(3)]))
            .effect(&regenerate(this())),
    ])
    .card();
