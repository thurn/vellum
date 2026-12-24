// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterfall Aerialist {3}{U}
//! Creature — Djinn Wizard, 3/1
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
// End of the generated card header.
// Provisional (unread 163d10e9ef01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterfallAerialist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
