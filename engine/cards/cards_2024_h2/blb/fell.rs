// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell {1}{B}
//! Sorcery
//!
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread f3fa585b4fff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
