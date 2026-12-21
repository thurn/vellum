// Generated from the card store by `just card header`: notes go below the end marker.
//! Southern Paladin {2}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! {W}{W}, {T}: Destroy target red permanent.
// End of the generated card header.
// Phase draft 4f6104cef512: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SouthernPaladin
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Colors(Colors::RED),
            ))
            .effect(&destroy(target())),
    ])
    .card();
