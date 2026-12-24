// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka Dunecaster {W}
//! Creature — Human Wizard, 0/2
//!
//! {1}{W}, {T}: Tap target creature without flying.
// End of the generated card header.
// Provisional (unread 8b9f4c2a6486, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromokaDunecaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
