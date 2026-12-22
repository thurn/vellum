// Generated from the card store by `just card header`: notes go below the end marker.
//! Miscast {U}
//! Instant
//!
//! Counter target instant or sorcery spell unless its controller pays {3}.
// End of the generated card header.
// Phase draft 4bf5156648e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Miscast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
