// Generated from the card store by `just card header`: notes go below the end marker.
//! Violent Echoes {2}{R}{R}
//! Instant
//!
//! Violent Echoes deals 6 damage to target creature or planeswalker. If excess damage was dealt to
//! that permanent this way, empower Jace X, where X is that excess damage. (Put that many loyalty
//! counters on a Jace token you control. If you don't control one, first create a blue Jace
//! planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViolentEchoes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            if_then(
                Condition::Compare(
                    Amount::ExcessDamage(target()),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &Effect::Keyword(&KeywordEffect::EmpowerJace(Amount::ExcessDamage(target()))),
            ),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
