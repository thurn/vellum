// Generated from the card store by `just card header`: notes go below the end marker.
//! Drop Tower
//! Artifact — Attraction
//!
//! Visit — Target creature gains flying until end of turn, or until any player rolls a 1, whichever
//! comes first.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DropTower
    .abilities(&[visit(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurnOrRolled(1),
    ))
    .target(&TargetSpec::creature())])
    .card();
