// Generated from the card store by `just card header`: notes go below the end marker.
//! Cascade Seer {3}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! When this creature enters, scry X, where X is the number of creatures in your party. (Your party
//! consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread 4b6bf465b743, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CascadeSeer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&Effect::Scry {
            player: you(),
            count: Amount::Party(Players::You),
        })])
    .card();
