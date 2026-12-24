// Generated from the card store by `just card header`: notes go below the end marker.
//! Malachite Golem {6}
//! Artifact Creature — Golem, 5/3
//!
//! {1}{G}: This creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 591e6cdcc7ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalachiteGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
