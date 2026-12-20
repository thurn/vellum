// Generated from the card store by `just card header`: notes go below the end marker.
//! Rummaging Wizard {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! {2}{U}: Surveil 1. (Look at the top card of your library. You may put that card into your
//! graveyard.)
// End of the generated card header.
// Phase draft c3a2bb743efc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RummagingWizard
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&surveil(you(), 1))])
    .card();
