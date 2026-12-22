// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellweaver Eternal {1}{U}
//! Creature — Zombie Snake Wizard, 2/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
// End of the generated card header.
// Phase draft 68c049402d5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellweaverEternal
    .abilities(&[Ability::afflict(2), Ability::prowess()])
    .card();
