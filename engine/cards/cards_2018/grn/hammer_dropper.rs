// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer Dropper {2}{R}{W}
//! Creature — Giant Soldier, 5/2
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Provisional (unread a20452da5e35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerDropper
    .abilities(&[Ability::mentor()])
    .card();
