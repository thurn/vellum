// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Pyreling {1}{R}
//! Creature — Elemental Lizard, 1/3
//!
//! Whenever a source you control deals noncombat damage to an opponent, this creature gets +1/+0
//! and gains double strike until end of turn. (It deals both first-strike and regular combat
//! damage.)
// End of the generated card header.
// Provisional (unread 798c47036edb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ChandrasPyreling
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            Subject::A(Filter::Whose(&Players::You)),
            Dealing::Noncombat,
            DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
