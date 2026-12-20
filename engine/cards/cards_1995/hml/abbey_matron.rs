// Generated from the card store by `just card header`: notes go below the end marker.
//! Abbey Matron {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! {W}, {T}: This creature gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft e9244ca97890: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbbeyMatron
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
