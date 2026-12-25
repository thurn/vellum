// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Welcome {7}{R}
//! Instant
//!
//! Explosive Welcome deals 5 damage to any target and 3 damage to any other target. Add {R}{R}{R}.
// End of the generated card header.
// Provisional (unread 22e48647f9de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ExplosiveWelcome
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target().distinct(),
        ])
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(3),
            },
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3)),
        ]))])
    .card();
