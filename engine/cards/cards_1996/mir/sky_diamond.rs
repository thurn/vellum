// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread cde63cd8f1e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    ])
    .card();
