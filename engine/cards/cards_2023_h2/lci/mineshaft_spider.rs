// Generated from the card store by `just card header`: notes go below the end marker.
//! Mineshaft Spider {3}{G}
//! Creature — Spider, 3/4
//!
//! Reach
//! When this creature enters, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
// End of the generated card header.
// Provisional (unread d98fe493ea88, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineshaftSpider
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&may(you(), &mill(you(), 2)))])
    .card();
