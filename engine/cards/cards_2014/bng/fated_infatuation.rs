// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Infatuation {U}{U}{U}
//! Instant
//!
//! Create a token that's a copy of target creature you control. If it's your turn, scry 2.
// End of the generated card header.
// Phase draft 522051eac50d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatedInfatuation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            create_copy(you(), target()),
            if_then(Condition::TurnOf(Players::You), &scry(you(), 2)),
        ]))])
    .card();
