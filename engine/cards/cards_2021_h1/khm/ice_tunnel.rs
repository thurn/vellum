// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Tunnel
//! Snow Land — Island Swamp
//!
//! ({T}: Add {U} or {B}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 3083da43e7b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceTunnel
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
