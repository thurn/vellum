// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobbit's Sting {1}{W}
//! Instant
//!
//! Hobbit's Sting deals X damage to target creature, where X is the number of creatures you control
//! plus the number of Foods you control.
// End of the generated card header.
// Provisional (unread aee2939aeea1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HobbitsSting
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Food),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        })])
    .card();
