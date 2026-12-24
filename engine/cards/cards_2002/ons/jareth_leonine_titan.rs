// Generated from the card store by `just card header`: notes go below the end marker.
//! Jareth, Leonine Titan {3}{W}{W}{W}
//! Legendary Creature — Cat Giant, 4/7
//!
//! Whenever Jareth blocks, it gets +7/+7 until end of turn.
//! {W}: Jareth gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 851f2d750982, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JarethLeonineTitan
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&modify(
            this(),
            &[Modification::ModifyPt(7, 7)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
