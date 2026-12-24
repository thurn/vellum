// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Bloodseeker {1}{B}
//! Creature — Vampire, 2/2
//!
//! Lifelink
//! When this creature enters, target player mills two cards. (They put the top two cards of their
//! library into their graveyard.)
// End of the generated card header.
// Provisional (unread c3a5efd0191a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateBloodseeker
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .card();
