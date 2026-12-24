// Generated from the card store by `just card header`: notes go below the end marker.
//! Eviscerate {3}{B}
//! Sorcery
//!
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread e1525686e60d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eviscerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
