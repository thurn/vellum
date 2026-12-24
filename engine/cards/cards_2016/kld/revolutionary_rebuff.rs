// Generated from the card store by `just card header`: notes go below the end marker.
//! Revolutionary Rebuff {1}{U}
//! Instant
//!
//! Counter target nonartifact spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (unread 951cd3a2286d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevolutionaryRebuff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
