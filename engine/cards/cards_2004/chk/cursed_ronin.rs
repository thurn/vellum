// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Ronin {3}{B}
//! Creature — Human Samurai, 1/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft a05f13d4fd87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
