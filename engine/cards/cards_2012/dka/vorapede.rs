// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorapede {2}{G}{G}{G}
//! Creature — Insect, 5/4
//!
//! Vigilance, trample
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 0ff76f323310: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vorapede
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::undying()])
    .card();
