// Generated from the card store by `just card header`: notes go below the end marker.
//! Civic Guildmage {W}
//! Creature — Human Wizard, 1/1
//!
//! {G}, {T}: Target creature gets +0/+1 until end of turn.
//! {U}, {T}: Put target creature you control on top of its owner's library.
// End of the generated card header.
// Provisional (unread b06da4726903, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CivicGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
