// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorapede {2}{G}{G}{G}
//! Creature — Insect, 5/4
//!
//! Vigilance, trample
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 0ff76f323310, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vorapede
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::undying()])
    .card();
