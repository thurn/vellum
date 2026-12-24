// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Age General {1}{R}
//! Creature — Spirit Warrior, 2/2
//!
//! {T}: Attacking Spirits get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b48ae11965ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodAgeGeneral
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
