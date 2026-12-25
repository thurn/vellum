// Generated from the card store by `just card header`: notes go below the end marker.
//! Unleash Shell {3}{R}{R}
//! Instant
//!
//! Unleash Shell deals 5 damage to target creature or planeswalker and 2 damage to that permanent's
//! controller.
// End of the generated card header.
// Provisional (unread 462be539deb9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnleashShell
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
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
                amount: Amount::Fixed(5),
            },
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
