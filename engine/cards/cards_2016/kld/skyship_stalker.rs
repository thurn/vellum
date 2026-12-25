// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyship Stalker {2}{R}{R}
//! Creature — Cat Dragon, 3/3
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
//! {R}: This creature gains first strike until end of turn.
//! {R}: This creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 4bbd9f433b0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshipStalker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
