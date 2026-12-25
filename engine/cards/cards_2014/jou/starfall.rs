// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfall {4}{R}
//! Instant
//!
//! Starfall deals 3 damage to target creature. If that creature is an enchantment, Starfall deals 3
//! damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 6090a3ae2561, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Starfall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Types(Types::ENCHANTMENT),
                ),
                &deal_damage_to(controller_of(target()), 3),
            ),
        ]))])
    .card();
