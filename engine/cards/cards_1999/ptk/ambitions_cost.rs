// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambition's Cost {3}{B}
//! Sorcery
//!
//! You draw three cards and lose 3 life.
// End of the generated card header.
// Provisional (unread 4b83ad27129c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbitionsCost
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), lose_life(you(), 3)]))])
    .card();
