// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Priest {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}{W}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 1fa95593b679, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianPriest
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}{W}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
