// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Trainee {B}
//! Creature — Human Minion, 1/1
//!
//! Sacrifice this creature: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Phase draft 80b3a6b3cba3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalTrainee
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
