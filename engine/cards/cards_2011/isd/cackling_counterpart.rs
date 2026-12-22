// Generated from the card store by `just card header`: notes go below the end marker.
//! Cackling Counterpart {1}{U}{U}
//! Instant
//!
//! Create a token that's a copy of target creature you control.
//! Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 20909755ed39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CacklingCounterpart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}{U}"),
        parts: &[],
    }])
    .card();
