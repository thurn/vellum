// Generated from the card store by `just card header`: notes go below the end marker.
//! Mineshaft Spider {3}{G}
//! Creature — Spider, 3/4
//!
//! Reach
//! When this creature enters, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
// End of the generated card header.
// Phase draft d98fe493ea88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineshaftSpider
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&may(you(), &mill(you(), 2)))])
    .card();
