// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwater Hypnotist {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! Inspired — Whenever this creature becomes untapped, target creature an opponent controls gets
//! -3/-0 until end of turn.
// End of the generated card header.
// Phase draft 8ad043588cb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwaterHypnotist
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
