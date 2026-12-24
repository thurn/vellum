// Generated from the card store by `just card header`: notes go below the end marker.
//! Lens Flare {4}{W}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Lens Flare deals 5 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 762252ce814c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LensFlare
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
