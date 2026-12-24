// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 620a7128b623, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();
