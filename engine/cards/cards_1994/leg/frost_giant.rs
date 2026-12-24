// Generated from the card store by `just card header`: notes go below the end marker.
//! Frost Giant {3}{R}{R}{R}
//! Creature — Giant, 4/4
//!
//! Rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Provisional (unread b9e7797c3079, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostGiant.abilities(&[Ability::rampage(2)]).card();
