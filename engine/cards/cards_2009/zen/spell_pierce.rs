// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Pierce {U}
//! Instant
//!
//! Counter target noncreature spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (unread 31926372c41d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellPierce
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
