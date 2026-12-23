// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomakul Honor Guard {1}{G}
//! Creature — Human Soldier, 3/1
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
// End of the generated card header.
// Phase draft 6fa76caa66fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomakulHonorGuard
    .abilities(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
