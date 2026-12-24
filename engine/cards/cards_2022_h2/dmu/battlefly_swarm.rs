// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefly Swarm {B}
//! Creature — Phyrexian Insect, 1/1
//!
//! Flying
//! {B}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread cb01df431235, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleflySwarm
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
