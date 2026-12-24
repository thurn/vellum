// Generated from the card store by `just card header`: notes go below the end marker.
//! Vector Asp {1}
//! Artifact Creature — Phyrexian Snake, 1/1
//!
//! {B}: This creature gains infect until end of turn. (It deals damage to creatures in the form of
//! -1/-1 counters and to players in the form of poison counters.)
// End of the generated card header.
// Provisional (unread 45b9c0bf2d55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectorAsp
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INFECT)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
