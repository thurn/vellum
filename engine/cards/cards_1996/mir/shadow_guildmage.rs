// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Guildmage {B}
//! Creature — Human Wizard, 1/1
//!
//! {U}, {T}: Put target creature you control on top of its owner's library.
//! {R}, {T}: This creature deals 1 damage to any target and 1 damage to you.
// End of the generated card header.
// Provisional (unread 020291b6b0be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(1),
                deal_damage_to(you(), 1),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
