// Generated from the card store by `just card header`: notes go below the end marker.
//! Cadaverous Knight {2}{B}
//! Creature — Zombie Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {1}{B}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 86527c0585f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CadaverousKnight
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}{B}"))).effect(&regenerate(this())),
        Ability::flanking(),
    ])
    .card();
