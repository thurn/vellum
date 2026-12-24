// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion Strike {3}{B}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Exile target creature.
// End of the generated card header.
// Provisional (unread 718a79877322, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OblivionStrike
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();
