// Generated from the card store by `just card header`: notes go below the end marker.
//! Worn Powerstone {3}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WornPowerstone
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
    ])
    .card();
