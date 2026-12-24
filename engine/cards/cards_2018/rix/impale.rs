// Generated from the card store by `just card header`: notes go below the end marker.
//! Impale {2}{B}{B}
//! Sorcery
//!
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread 228839f0836e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Impale
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
