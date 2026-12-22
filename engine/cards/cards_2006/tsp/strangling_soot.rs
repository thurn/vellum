// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangling Soot {2}{B}
//! Instant
//!
//! Destroy target creature with toughness 3 or less.
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft afbea31caaf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
