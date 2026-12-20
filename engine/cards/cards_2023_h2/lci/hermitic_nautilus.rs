// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermitic Nautilus {1}{U}
//! Artifact Creature — Nautilus, 1/4
//!
//! Vigilance
//! {1}{U}: This creature gets +3/-3 until end of turn.
// End of the generated card header.
// Phase draft dbb4047114f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HermiticNautilus
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, -3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
