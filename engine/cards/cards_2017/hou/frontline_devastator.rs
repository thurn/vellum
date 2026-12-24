// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Devastator {3}{R}
//! Creature — Zombie Minotaur Warrior, 3/3
//!
//! Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread f7020644c0c3, rulings, ui): `just set debt` says what is left to settle.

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
