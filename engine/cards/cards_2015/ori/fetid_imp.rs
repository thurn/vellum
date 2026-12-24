// Generated from the card store by `just card header`: notes go below the end marker.
//! Fetid Imp {1}{B}
//! Creature — Imp, 1/2
//!
//! Flying
//! {B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread b90880b50668, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FetidImp
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
