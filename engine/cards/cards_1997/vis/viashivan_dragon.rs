// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashivan Dragon {2}{R}{R}{G}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
//! {G}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 8fde59640bd3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashivanDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
