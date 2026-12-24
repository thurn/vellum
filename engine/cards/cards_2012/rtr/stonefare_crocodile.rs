// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonefare Crocodile {2}{G}
//! Creature — Crocodile, 3/2
//!
//! {2}{B}: This creature gains lifelink until end of turn. (Damage dealt by this creature also
//! causes you to gain that much life.)
// End of the generated card header.
// Provisional (unread 155cade86276, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonefareCrocodile
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
