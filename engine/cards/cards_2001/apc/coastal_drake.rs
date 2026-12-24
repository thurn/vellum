// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Drake {2}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! {1}{U}, {T}: Return target Kavu to its owner's hand.
// End of the generated card header.
// Provisional (unread 15a4f9e8c462, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Kavu),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
