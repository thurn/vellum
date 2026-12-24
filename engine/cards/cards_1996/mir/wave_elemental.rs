// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave Elemental {2}{U}{U}
//! Creature — Elemental, 2/3
//!
//! {U}, {T}, Sacrifice this creature: Tap up to three target creatures without flying.
// End of the generated card header.
// Provisional (unread 37aa595632fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaveElemental
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
