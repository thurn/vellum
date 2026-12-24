// Generated from the card store by `just card header`: notes go below the end marker.
//! Miscast {U}
//! Instant
//!
//! Counter target instant or sorcery spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (unread 4bf5156648e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Miscast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
