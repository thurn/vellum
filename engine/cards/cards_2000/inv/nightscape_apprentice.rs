// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightscape Apprentice {B}
//! Creature — Zombie Wizard, 1/1
//!
//! {U}, {T}: Put target creature you control on top of its owner's library.
//! {R}, {T}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 991dd3c62eb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightscapeApprentice
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
