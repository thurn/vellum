// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Scolding {U}
//! Instant
//!
//! Counter target creature spell with power or toughness 2 or less.
// End of the generated card header.
// Phase draft f2360cc501cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternScolding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[power_at_most(2), toughness_at_most(2)]),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
