// Generated from the card store by `just card header`: notes go below the end marker.
//! Moopsy {G}
//! Creature — Beast, 1/1
//!
//! Deathtouch
//! {2}: This creature gains reach until end of turn.
// End of the generated card header.
// Provisional (unread 6efaca0a4d9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moopsy
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
