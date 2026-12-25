// Generated from the card store by `just card header`: notes go below the end marker.
//! Sagittars' Volley {2}{G}
//! Instant
//!
//! Destroy target creature with flying. Sagittars' Volley deals 1 damage to each creature with
//! flying your opponents control.
// End of the generated card header.
// Provisional (unread 2a4f065ba1b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SagittarsVolley
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                amount: Amount::Fixed(1),
            },
        ]))])
    .card();
