// Generated from the card store by `just card header`: notes go below the end marker.
//! Frost Bite {R}
//! Snow Instant
//!
//! Frost Bite deals 2 damage to target creature or planeswalker. If you control three or more snow
//! permanents, it deals 3 damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostBite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
