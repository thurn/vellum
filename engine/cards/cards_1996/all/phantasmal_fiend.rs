// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Fiend {3}{B}
//! Creature — Illusion, 1/5
//!
//! {B}: This creature gets +1/-1 until end of turn.
//! {1}{U}: Switch this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread af6d10da6919, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalFiend
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();
