// Generated from the card store by `just card header`: notes go below the end marker.
//! Immolating Souleater {2}
//! Artifact Creature — Phyrexian Dog, 1/1
//!
//! {R/P}: This creature gets +1/+0 until end of turn. ({R/P} can be paid with either {R} or 2
//! life.)
// End of the generated card header.
// Phase draft 97807f3f82da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmolatingSouleater
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/P}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
