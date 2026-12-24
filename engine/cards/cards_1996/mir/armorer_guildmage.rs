// Generated from the card store by `just card header`: notes go below the end marker.
//! Armorer Guildmage {R}
//! Creature — Human Wizard, 1/1
//!
//! {B}, {T}: Target creature gets +1/+0 until end of turn.
//! {G}, {T}: Target creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 01d8287f26dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorerGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
