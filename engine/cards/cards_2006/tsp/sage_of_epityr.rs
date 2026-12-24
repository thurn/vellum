// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Epityr {U}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, look at the top four cards of your library, then put them back in any
//! order.
// End of the generated card header.
// Provisional (unread b6776cad86c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfEpityr
    .abilities(&[when_enters(&reorder_top(you(), 4)).joined(&[vellum_card::Join::Then])])
    .card();
