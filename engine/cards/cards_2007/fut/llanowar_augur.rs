// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Augur {G}
//! Creature — Elf Shaman, 0/3
//!
//! Sacrifice this creature: Target creature gets +3/+3 and gains trample until end of turn.
//! Activate only during your upkeep.
// End of the generated card header.
// Phase draft dd863ed34053: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarAugur
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
