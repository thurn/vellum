// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimeshield Frost Giant {3}{U}{U}
//! Creature — Giant Warrior, 4/5
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
// End of the generated card header.
// Phase draft 2323e73d9d3d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimeshieldFrostGiant
    .abilities(&[Ability::ward(Cost::mana(mana("{3}")))])
    .card();
