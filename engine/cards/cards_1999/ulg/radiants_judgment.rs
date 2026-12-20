// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant's Judgment {2}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft b9f2e3a3c212: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantsJudgment
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
