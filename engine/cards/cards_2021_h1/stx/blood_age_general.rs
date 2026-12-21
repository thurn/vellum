// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Age General {1}{R}
//! Creature — Spirit Warrior, 2/2
//!
//! {T}: Attacking Spirits get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft b48ae11965ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
