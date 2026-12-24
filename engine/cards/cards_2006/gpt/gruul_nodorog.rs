// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Nodorog {4}{G}{G}
//! Creature — Beast, 4/4
//!
//! {R}: This creature gains menace until end of turn. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread a5bed7547e38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulNodorog
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
