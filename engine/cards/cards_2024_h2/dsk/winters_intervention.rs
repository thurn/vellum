// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter's Intervention {1}{B}
//! Instant
//!
//! Winter's Intervention deals 2 damage to target creature. You gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WintersIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
