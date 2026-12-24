// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Ronin {3}{B}
//! Creature — Human Samurai, 1/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread a05f13d4fd87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedRonin
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
