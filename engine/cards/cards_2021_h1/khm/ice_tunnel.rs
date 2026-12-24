// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Tunnel
//! Snow Land — Island Swamp
//!
//! ({T}: Add {U} or {B}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft 3083da43e7b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceTunnel
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
