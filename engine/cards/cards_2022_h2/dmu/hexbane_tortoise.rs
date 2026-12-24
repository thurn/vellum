// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexbane Tortoise {2}{G}
//! Creature — Turtle, 3/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.
// Provisional (unread dee2af7da8e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexbaneTortoise
    .abilities(&[Ability::enlist(), Ability::ward(Cost::mana(mana("{2}")))])
    .card();
