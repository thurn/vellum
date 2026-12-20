// Generated from the card store by `just card header`: notes go below the end marker.
//! Caller of Gales {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {1}{U}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 54075f30aadd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallerOfGales
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
