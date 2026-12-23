// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust Monster {2}{R}
//! Creature — Beast, 2/1
//!
//! First strike
//! Sacrifice an artifact: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 79aad4216103: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustMonster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
