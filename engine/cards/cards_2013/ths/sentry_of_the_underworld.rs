// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentry of the Underworld {3}{W}{B}
//! Creature — Griffin Skeleton, 3/3
//!
//! Flying, vigilance
//! {W}{B}, Pay 3 life: Regenerate this creature.
// End of the generated card header.
// Provisional (unread aab31e18d276, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentryOfTheUnderworld
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{B}"), &[CostPart::Life(3)]))
            .effect(&regenerate(this())),
    ])
    .card();
