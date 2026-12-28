// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanglewalker {2}{G}
//! Creature — Dryad, 2/2
//!
//! Each creature you control can't be blocked as long as defending player controls an artifact
//! land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact land."
const ARTIFACT_LAND: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]);

pub static CARD: CardDef = Printed::Tanglewalker
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(creature_you_control()),
        BlockedBy::DefendingPlayerControls(&ARTIFACT_LAND),
    ))])
    .card();
