// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Pierce {U}
//! Instant
//!
//! Counter target noncreature spell unless its controller pays {2}.
// End of the generated card header.
// Phase draft 31926372c41d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellPierce
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
