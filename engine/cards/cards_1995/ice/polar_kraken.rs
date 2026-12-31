// Generated from the card store by `just card header`: notes go below the end marker.
//! Polar Kraken {8}{U}{U}{U}
//! Creature — Kraken, 11/11
//!
//! Trample
//! This creature enters tapped.
//! Cumulative upkeep—Sacrifice a land. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolarKraken
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cumulative_upkeep(Cost::of_parts(&[CostPart::sacrifice(land())])),
    ])
    .card();
