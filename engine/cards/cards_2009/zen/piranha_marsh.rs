// Generated from the card store by `just card header`: notes go below the end marker.
//! Piranha Marsh
//! Land
//!
//! This land enters tapped.
//! When this land enters, target player loses 1 life.
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft acfa685027c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiranhaMarsh
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    ])
    .card();
