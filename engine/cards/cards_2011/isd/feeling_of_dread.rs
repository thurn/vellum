// Generated from the card store by `just card header`: notes go below the end marker.
//! Feeling of Dread {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
//! Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 5e57a9f38ec5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeelingOfDread
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}"),
        parts: &[],
    }])
    .card();
