// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Leucrocota {3}{G}
//! Creature — Beast, 2/4
//!
//! Vigilance
//! {6}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it
//! becomes monstrous.)
// End of the generated card header.
// Phase draft 7eabab3e6e7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousLeucrocota
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{G}"))).effect(&monstrosity(3))])
    .card();
