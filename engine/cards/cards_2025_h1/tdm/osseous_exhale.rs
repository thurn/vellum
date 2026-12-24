// Generated from the card store by `just card header`: notes go below the end marker.
//! Osseous Exhale {1}{W}
//! Instant
//!
//! As an additional cost to cast this spell, you may behold a Dragon. (You may choose a Dragon you
//! control or reveal a Dragon card from your hand.)
//! Osseous Exhale deals 5 damage to target attacking or blocking creature. If a Dragon was beheld,
//! you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OsseousExhale
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold(&Filter::Subtype(Subtype::Dragon))],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            if_then(
                Condition::Paid(CastingKind::Additional),
                &gain_life(you(), 2),
            ),
        ]))])
    .card();
