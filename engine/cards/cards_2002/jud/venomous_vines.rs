// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomous Vines {2}{G}{G}
//! Sorcery
//!
//! Destroy target enchanted permanent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomousVines
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Enchanted { ours: false }))
        .effect(&destroy(target()))])
    .card();
