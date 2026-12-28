// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Cutthroat {3}{B}{B}
//! Creature — Zombie, 3/4
//!
//! Morph—Pay 5 life. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieCutthroat
    .casting(&[CastingOption::Morph(Cost::of_parts(&[CostPart::Life(5)]))])
    .card();
