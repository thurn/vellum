// Generated from the card store by `just card header`: notes go below the end marker.
//! Steer Clear {W}
//! Instant
//!
//! Steer Clear deals 2 damage to target attacking or blocking creature. Steer Clear deals 4 damage
//! to that creature instead if you controlled a Mount as you cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control a Mount", which the spell asks as it is cast.
static A_MOUNT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Mount),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SteerClear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &Condition::AsCast(&A_MOUNT),
                then: &Amount::Fixed(4),
                otherwise: &Amount::Fixed(2),
            },
        })])
    .card();
