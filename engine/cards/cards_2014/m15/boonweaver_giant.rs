// Generated from the card store by `just card header`: notes go below the end marker.
//! Boonweaver Giant {6}{W}
//! Creature — Giant Monk, 4/4
//!
//! When this creature enters, you may search your graveyard, hand, and/or library for an Aura card
//! and put it onto the battlefield attached to this creature. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonweaverGiant
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: you(),
            owner: &Players::You,
            zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::Subtype(Subtype::Aura),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefieldAttachedToThis,
            either: true,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
