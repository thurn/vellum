// Generated from the card store by `just card header`: notes go below the end marker.
//! Leering Gargoyle {1}{W}{U}
//! Creature — Gargoyle, 2/2
//!
//! Flying
//! {T}: This creature gets -2/+2 and loses flying until end of turn.
// End of the generated card header.
// Provisional (unread cbcfad63fafc, rulings, ui): `just set debt` says what is left to settle.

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
