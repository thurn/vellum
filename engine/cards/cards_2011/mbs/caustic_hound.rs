// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Hound {5}{B}
//! Creature — Phyrexian Dog, 4/4
//!
//! When this creature dies, each player loses 4 life.
// End of the generated card header.
// Provisional (unread a4ec337a28dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CausticHound
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_player(), 4))])
    .card();
