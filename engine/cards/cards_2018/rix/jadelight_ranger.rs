// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadelight Ranger {1}{G}{G}
//! Creature — Merfolk Scout Ranger, 2/1
//!
//! When this creature enters, it explores, then it explores again. (Reveal the top card of your
//! library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this
//! creature, then put the card back or put it into your graveyard. Then repeat this process.)
// End of the generated card header.
// Provisional (unread 3a271d1a664c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadelightRanger
    .abilities(&[when_enters(&sequence(&[explore(this()), explore(this())]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
