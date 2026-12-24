// Generated from the card store by `just card header`: notes go below the end marker.
//! Unsettling Twins {3}{W}
//! Creature — Human, 2/2
//!
//! When this creature enters, manifest dread. (Look at the top two cards of your library. Put one
//! onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face
//! up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (unread d9bf7c883cd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnsettlingTwins
    .abilities(&[when_enters(&manifest_dread(you()))])
    .card();
