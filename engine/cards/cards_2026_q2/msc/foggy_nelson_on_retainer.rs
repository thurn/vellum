// Generated from the card store by `just card header`: notes go below the end marker.
//! Foggy Nelson, On Retainer {2}{W}
//! Legendary Creature — Human Advisor, 1/3
//!
//! Flash
//! When Foggy Nelson enters, put a +1/+1 counter on another target creature you control. It gains
//! hexproof until end of turn. (It can't be the target of spells or abilities your opponents
//! control.)
// End of the generated card header.
// Phase draft 0a70292e8f88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoggyNelsonOnRetainer
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
