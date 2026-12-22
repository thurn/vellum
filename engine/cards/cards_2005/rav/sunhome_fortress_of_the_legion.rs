// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunhome, Fortress of the Legion
//! Land
//!
//! {T}: Add {C}.
//! {2}{R}{W}, {T}: Target creature gains double strike until end of turn.
// End of the generated card header.
// Phase draft 86750c9ffa26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunhomeFortressOfTheLegion
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}{R}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
