// Generated from the card store by `just card header`: notes go below the end marker.
//! Svyelunite Priest {1}{U}
//! Creature — Merfolk Cleric, 1/1
//!
//! {U}{U}, {T}: Target creature gains shroud until end of turn. Activate only during your upkeep.
//! (It can't be the target of spells or abilities.)
// End of the generated card header.
// Phase draft 3b1c1eb62a9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SvyelunitePriest
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
