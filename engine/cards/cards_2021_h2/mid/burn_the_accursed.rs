// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn the Accursed {4}{R}
//! Instant
//!
//! Burn the Accursed deals 5 damage to target creature and 2 damage to that creature's controller.
//! If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (unread 69af4400be4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnTheAccursed
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            deal_damage_to(controller_of(target()), 2),
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
