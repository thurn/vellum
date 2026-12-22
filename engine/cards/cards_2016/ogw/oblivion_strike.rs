// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion Strike {3}{B}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Exile target creature.
// End of the generated card header.
// Phase draft 718a79877322: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OblivionStrike
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();
