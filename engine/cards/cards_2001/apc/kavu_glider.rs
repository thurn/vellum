// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Glider {2}{R}
//! Creature — Kavu, 2/1
//!
//! {W}: This creature gets +0/+1 until end of turn.
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 85fbce555dce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuGlider
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
