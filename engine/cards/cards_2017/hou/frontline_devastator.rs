// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Devastator {3}{R}
//! Creature — Zombie Minotaur Warrior, 3/3
//!
//! Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft f7020644c0c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontlineDevastator
    .abilities(&[
        Ability::afflict(2),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
