// Generated from the card store by `just card header`: notes go below the end marker.
//! Swooping Talon {4}{W}{W}
//! Creature — Bird Soldier, 2/6
//!
//! Flying
//! {1}: This creature loses flying until end of turn.
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
// End of the generated card header.
// Provisional (unread 5c7511750610, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwoopingTalon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::PROVOKE,
    ])
    .card();
