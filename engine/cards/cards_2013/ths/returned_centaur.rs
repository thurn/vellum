// Generated from the card store by `just card header`: notes go below the end marker.
//! Returned Centaur {3}{B}
//! Creature — Zombie Centaur, 2/4
//!
//! When this creature enters, target player mills four cards.
// End of the generated card header.
// Provisional (unread 8191ced4ae7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnedCentaur
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4))])
    .card();
