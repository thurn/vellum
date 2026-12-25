// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelmed Apprentice {U}
//! Creature — Human Wizard, 1/2
//!
//! When this creature enters, each opponent mills two cards. Then you scry 2. (Look at the top two
//! cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Provisional (unread 512c215420ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmedApprentice
    .abilities(&[when_enters(&sequence(&[
        mill(each_opponent(), 2),
        scry(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::StopThen])])
    .card();
