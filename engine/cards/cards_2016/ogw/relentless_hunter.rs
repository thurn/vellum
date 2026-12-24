// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Hunter {1}{R}{G}
//! Creature — Human Warrior, 3/3
//!
//! {1}{R}{G}: This creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread b51e6c3ea2df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessHunter
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
