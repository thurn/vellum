// Generated from the card store by `just card header`: notes go below the end marker.
//! Truefire Paladin {R}{W}
//! Creature — Human Knight, 2/2
//!
//! Vigilance
//! {R}{W}: This creature gets +2/+0 until end of turn.
//! {R}{W}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 85c7e9fc5d4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TruefirePaladin
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
