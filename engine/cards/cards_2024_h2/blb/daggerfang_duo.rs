// Generated from the card store by `just card header`: notes go below the end marker.
//! Daggerfang Duo {2}{B}
//! Creature — Rat Squirrel, 3/2
//!
//! Deathtouch
//! When this creature enters, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
// End of the generated card header.
// Phase draft 13e4d34664ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaggerfangDuo
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&may(you(), &mill(you(), 2)))])
    .card();
