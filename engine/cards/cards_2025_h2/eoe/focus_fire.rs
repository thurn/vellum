// Generated from the card store by `just card header`: notes go below the end marker.
//! Focus Fire {W}
//! Instant
//!
//! Focus Fire deals X damage to target attacking or blocking creature, where X is 2 plus the number
//! of creatures and/or Spacecraft you control.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FocusFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Spacecraft),
                    ]),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        })])
    .card();
