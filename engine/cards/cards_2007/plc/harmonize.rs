// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonize {2}{G}{G}
//! Sorcery
//!
//! Draw three cards.
// End of the generated card header.
// Provisional (unread 42e1007093f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Harmonize
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
