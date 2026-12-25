// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom's Servo-Guards {1}{B}
//! Artifact Creature — Robot Villain, 2/2
//!
//! When this creature enters, you gain 2 life and mill two cards. (Put the top two cards of your
//! library into your graveyard.)
// End of the generated card header.
// Provisional (unread 458fb690fb33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomsServoGuards
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 2),
        mill(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
