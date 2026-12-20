// Generated from the card store by `just card header`: notes go below the end marker.
//! Bant Battlemage {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! {G}, {T}: Target creature gains trample until end of turn.
//! {U}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft aca443f03a02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BantBattlemage
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
