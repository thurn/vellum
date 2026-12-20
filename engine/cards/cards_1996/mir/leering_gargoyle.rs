// Generated from the card store by `just card header`: notes go below the end marker.
//! Leering Gargoyle {1}{W}{U}
//! Creature — Gargoyle, 2/2
//!
//! Flying
//! {T}: This creature gets -2/+2 and loses flying until end of turn.
// End of the generated card header.
// Phase draft cbcfad63fafc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeeringGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(-2, 2),
            Modification::LoseKeywords(Keywords::FLYING),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
