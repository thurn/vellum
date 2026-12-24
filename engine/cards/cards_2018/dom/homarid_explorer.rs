// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid Explorer {3}{U}
//! Creature — Homarid Scout, 3/3
//!
//! When this creature enters, target player mills four cards.
// End of the generated card header.
// Provisional (unread 37980175ee3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomaridExplorer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4))])
    .card();
