// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan's Lightblades {1}{W}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Kellan's Lightblades deals 3 damage to target attacking or blocking creature. If this spell was
//! bargained, destroy that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KellansLightblades
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&if_else(
            Condition::Paid(CastingKind::Bargain),
            &destroy(target()),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .casting(&[CastingOption::Bargain])
    .card();
