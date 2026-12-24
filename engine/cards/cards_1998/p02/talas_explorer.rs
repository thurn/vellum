// Generated from the card store by `just card header`: notes go below the end marker.
//! Talas Explorer {1}{U}
//! Creature — Human Pirate Scout, 1/1
//!
//! Flying
//! When this creature enters, look at target opponent's hand.
// End of the generated card header.
// Provisional (unread a86327637ddf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalasExplorer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
