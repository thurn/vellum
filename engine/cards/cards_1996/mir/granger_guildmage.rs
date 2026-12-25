// Generated from the card store by `just card header`: notes go below the end marker.
//! Granger Guildmage {G}
//! Creature — Human Wizard, 1/1
//!
//! {R}, {T}: This creature deals 1 damage to any target and 1 damage to you.
//! {W}, {T}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 7a89e7208bce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrangerGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(1),
                deal_damage_to(you(), 1),
            ])),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
