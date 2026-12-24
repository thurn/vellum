// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Waltzer {2}{R}{W}
//! Creature — Vampire, 1/3
//!
//! Flying, haste
//! At the beginning of combat on your turn, up to two target creatures you control each get +1/+0
//! until end of turn.
// End of the generated card header.
// Phase draft 7f36c08c7c08: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovWaltzer
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
