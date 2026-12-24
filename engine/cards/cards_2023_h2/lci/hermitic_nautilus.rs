// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermitic Nautilus {1}{U}
//! Artifact Creature — Nautilus, 1/4
//!
//! Vigilance
//! {1}{U}: This creature gets +3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread dbb4047114f9, rulings, ui): `just set debt` says what is left to settle.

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
