// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangling Soot {2}{B}
//! Instant
//!
//! Destroy target creature with toughness 3 or less.
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread afbea31caaf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StranglingSoot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(3)]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}"),
        parts: &[],
    }])
    .card();
