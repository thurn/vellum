// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Adept {1}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! {U}{U}{U}, {T}: Return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft a65139366c3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalAdept
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
