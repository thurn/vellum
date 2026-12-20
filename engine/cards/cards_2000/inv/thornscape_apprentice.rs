// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornscape Apprentice {G}
//! Creature — Human Wizard, 1/1
//!
//! {R}, {T}: Target creature gains first strike until end of turn.
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 28f7edd03b18: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornscapeApprentice
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
