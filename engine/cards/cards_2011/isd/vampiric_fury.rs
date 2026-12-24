// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Fury {1}{R}
//! Instant
//!
//! Vampire creatures you control get +2/+0 and gain first strike until end of turn. (They deal
//! combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (unread c3788a25bf57, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampiricFury
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Vampire),
        ])),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
