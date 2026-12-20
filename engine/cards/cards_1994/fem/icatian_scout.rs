// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Scout {W}
//! Creature — Human Soldier Scout, 1/1
//!
//! {1}, {T}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 93b5d1115489: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianScout
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
