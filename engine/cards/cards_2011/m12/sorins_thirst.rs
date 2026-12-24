// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin's Thirst {B}{B}
//! Instant
//!
//! Sorin's Thirst deals 2 damage to target creature and you gain 2 life.
// End of the generated card header.
// Provisional (unread a5439fae1cb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorinsThirst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            gain_life(you(), 2),
        ]))])
    .card();
