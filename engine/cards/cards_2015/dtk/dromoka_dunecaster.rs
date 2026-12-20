// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka Dunecaster {W}
//! Creature — Human Wizard, 0/2
//!
//! {1}{W}, {T}: Tap target creature without flying.
// End of the generated card header.
// Phase draft 8b9f4c2a6486: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
