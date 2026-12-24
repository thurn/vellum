// Generated from the card store by `just card header`: notes go below the end marker.
//! Moltensteel Dragon {4}{R/P}{R/P}
//! Artifact Creature — Phyrexian Dragon, 4/4
//!
//! ({R/P} can be paid with either {R} or 2 life.)
//! Flying
//! {R/P}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 7a2f375c92b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltensteelDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/P}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
