// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Lightning {2}{R}
//! Instant
//!
//! Choose one —
//! • Barbed Lightning deals 3 damage to target creature.
//! • Barbed Lightning deals 3 damage to target player or planeswalker.
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedLightning
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &deal_damage_to_any_target(3),
            &[TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            )],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card();
