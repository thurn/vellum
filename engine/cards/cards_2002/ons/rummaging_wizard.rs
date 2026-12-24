// Generated from the card store by `just card header`: notes go below the end marker.
//! Rummaging Wizard {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! {2}{U}: Surveil 1. (Look at the top card of your library. You may put that card into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread c3a2bb743efc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RummagingWizard
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&surveil(you(), 1))])
    .card();
