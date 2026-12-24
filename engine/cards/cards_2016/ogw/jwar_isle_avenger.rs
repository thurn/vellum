// Generated from the card store by `just card header`: notes go below the end marker.
//! Jwar Isle Avenger {4}{U}
//! Creature — Sphinx, 3/3
//!
//! Surge {2}{U} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Flying
// End of the generated card header.
// Provisional (unread aaf31982bbf3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JwarIsleAvenger
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{2}{U}"))])
    .card();
