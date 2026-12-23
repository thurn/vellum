// Generated from the card store by `just card header`: notes go below the end marker.
//! Sami, Wildcat Captain {4}{R}{W}
//! Legendary Creature — Human Artificer Rogue, 4/4
//!
//! Double strike, vigilance
//! Spells you cast have affinity for artifacts. (They cost {1} less to cast for each artifact you
//! control.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiWildcatCaptain
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&AFFINITY_FOR_ARTIFACTS)])
    .card();
