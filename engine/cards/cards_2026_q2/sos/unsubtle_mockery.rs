// Generated from the card store by `just card header`: notes go below the end marker.
//! Unsubtle Mockery {2}{R}
//! Instant
//!
//! Unsubtle Mockery deals 4 damage to target creature. Surveil 1. (Look at the top card of your
//! library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 3e812d8763cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnsubtleMockery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            surveil(you(), 1),
        ]))])
    .card();
