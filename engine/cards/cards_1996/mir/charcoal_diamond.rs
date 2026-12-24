// Generated from the card store by `just card header`: notes go below the end marker.
//! Charcoal Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread 0a972810d293, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharcoalDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    ])
    .card();
