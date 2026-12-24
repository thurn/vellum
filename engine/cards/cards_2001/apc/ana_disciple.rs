// Generated from the card store by `just card header`: notes go below the end marker.
//! Ana Disciple {G}
//! Creature — Human Wizard, 1/1
//!
//! {U}, {T}: Target creature gains flying until end of turn.
//! {B}, {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 97b04c8b1bd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnaDisciple
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
