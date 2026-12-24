// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Terminator Lord {3}{R}
//! Creature — Astartes Warrior, 3/3
//!
//! Lord of Chaos — At the beginning of combat on your turn, another target creature you control
//! gains double strike until end of turn.
// End of the generated card header.
// Phase draft 5fb00f2ec677: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosTerminatorLord
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Lord of Chaos")])
    .card();
