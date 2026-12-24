// Generated from the card store by `just card header`: notes go below the end marker.
//! Immolating Souleater {2}
//! Artifact Creature — Phyrexian Dog, 1/1
//!
//! {R/P}: This creature gets +1/+0 until end of turn. ({R/P} can be paid with either {R} or 2
//! life.)
// End of the generated card header.
// Provisional (unread 97807f3f82da, rulings, ui): `just set debt` says what is left to settle.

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
