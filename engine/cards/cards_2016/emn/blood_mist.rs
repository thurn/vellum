// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Mist {3}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, target creature you control gains double strike until
//! end of turn.
// End of the generated card header.
// Phase draft c375d034ece1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodMist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
