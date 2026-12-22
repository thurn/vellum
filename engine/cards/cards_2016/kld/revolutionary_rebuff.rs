// Generated from the card store by `just card header`: notes go below the end marker.
//! Revolutionary Rebuff {1}{U}
//! Instant
//!
//! Counter target nonartifact spell unless its controller pays {2}.
// End of the generated card header.
// Phase draft 951cd3a2286d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevolutionaryRebuff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
