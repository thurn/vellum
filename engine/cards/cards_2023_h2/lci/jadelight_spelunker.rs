// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadelight Spelunker {X}{G}
//! Creature — Merfolk Scout, 1/1
//!
//! When this creature enters, it explores X times. (To have it explore, reveal the top card of your
//! library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that
//! creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadelightSpelunker
    .abilities(&[when_enters(&do_times(&Amount::X, &explore(this())))])
    .card();
