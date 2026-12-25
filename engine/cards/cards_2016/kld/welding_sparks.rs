// Generated from the card store by `just card header`: notes go below the end marker.
//! Welding Sparks {2}{R}
//! Instant
//!
//! Welding Sparks deals X damage to target creature, where X is 3 plus the number of artifacts you
//! control.
// End of the generated card header.
// Provisional (unread 27920785e257, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeldingSparks
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(
                3,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        })])
    .card();
