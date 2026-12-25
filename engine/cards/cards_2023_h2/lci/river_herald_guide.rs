// Generated from the card store by `just card header`: notes go below the end marker.
//! River Herald Guide {2}{G}
//! Creature — Merfolk Scout, 3/1
//!
//! Vigilance
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread f12e32b37028, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverHeraldGuide
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&explore(this()))])
    .card();
