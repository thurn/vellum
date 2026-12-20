// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscape Apprentice {W}
//! Creature — Human Wizard, 1/1
//!
//! {G}, {T}: Target creature gets +1/+1 until end of turn.
//! {U}, {T}: Put target creature you control on top of its owner's library.
// End of the generated card header.
// Phase draft 0cdf1d460edb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscapeApprentice
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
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
