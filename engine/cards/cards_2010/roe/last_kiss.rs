// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Kiss {2}{B}
//! Instant
//!
//! Last Kiss deals 2 damage to target creature and you gain 2 life.
// End of the generated card header.
// Provisional (unread 3630fff09984, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastKiss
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
