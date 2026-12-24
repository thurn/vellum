// Generated from the card store by `just card header`: notes go below the end marker.
//! Abbey Matron {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! {W}, {T}: This creature gets +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread e9244ca97890, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbbeyMatron
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
