// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaper Guildmage {U}
//! Creature — Human Wizard, 1/1
//!
//! {W}, {T}: Target creature gains first strike until end of turn.
//! {B}, {T}: Target creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread d84f7ac1f6c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaperGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
