// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartfire Immolator {1}{R}
//! Creature — Human Wizard, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {R}, Sacrifice this creature: It deals damage equal to its power to target creature or
//! planeswalker.
// End of the generated card header.
// Provisional (unread 3c122ec81983, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartfireImmolator
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
