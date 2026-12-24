// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Empty Graves {3}{B}
//! Creature — Spirit, 4/1
//!
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 08feb0c23c6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfEmptyGraves
    .abilities(&[Ability::soulshift(3)])
    .card();
