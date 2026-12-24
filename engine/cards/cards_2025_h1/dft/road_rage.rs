// Generated from the card store by `just card header`: notes go below the end marker.
//! Road Rage {R}
//! Instant
//!
//! Road Rage deals X damage to target creature or planeswalker, where X is 2 plus the number of
//! Mounts and Vehicles you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoadRage
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[creature(), Filter::Types(Types::PLANESWALKER)]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Mount),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    yours(),
                ]))),
            ),
        })])
    .card();
