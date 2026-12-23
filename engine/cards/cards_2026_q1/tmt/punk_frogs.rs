// Generated from the card store by `just card header`: notes go below the end marker.
//! Punk Frogs {3}{G/U}{G/U}
//! Creature — Frog Mutant Rebel, 4/5
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
// End of the generated card header.
// Phase draft 439504760cd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunkFrogs
    .abilities(&[Ability::ward(Cost::mana(mana("{3}")))])
    .card();
