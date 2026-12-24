// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorching Shot {R}{R}
//! Sorcery
//!
//! Scorching Shot deals 5 damage to target creature.
// End of the generated card header.
// Provisional (unread 7e1c8f03fb37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchingShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
