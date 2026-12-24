// Generated from the card store by `just card header`: notes go below the end marker.
//! Northern Paladin {2}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! {W}{W}, {T}: Destroy target black permanent.
// End of the generated card header.
// Provisional (unread 8f59ba329e30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorthernPaladin
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Colors(Colors::BLACK),
            ))
            .effect(&destroy(target())),
    ])
    .card();
