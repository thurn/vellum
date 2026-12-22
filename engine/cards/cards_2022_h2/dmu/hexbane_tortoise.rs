// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexbane Tortoise {2}{G}
//! Creature — Turtle, 3/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.
// Phase draft dee2af7da8e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexbaneTortoise
    .abilities(&[Ability::enlist(), Ability::ward(Cost::mana(mana("{2}")))])
    .card();
