// Generated from the card store by `just card header`: notes go below the end marker.
//! Hematite Golem {4}
//! Artifact Creature — Golem, 1/4
//!
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 6106d0c7fe9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HematiteGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
