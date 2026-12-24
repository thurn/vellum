// Generated from the card store by `just card header`: notes go below the end marker.
//! Dega Disciple {W}
//! Creature — Human Wizard, 1/1
//!
//! {B}, {T}: Target creature gets -2/-0 until end of turn.
//! {R}, {T}: Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread fd0c64d4b8d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DegaDisciple
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
