// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Storm {3}{R}{R}
//! Instant
//!
//! Lava Storm deals 2 damage to each attacking creature or Lava Storm deals 2 damage to each
//! blocking creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaStorm
    .abilities(&[Ability::spell().effect(&one_of(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[creature(), Filter::Attacking]))),
            amount: Amount::Fixed(2),
        },
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[creature(), Filter::Blocking]))),
            amount: Amount::Fixed(2),
        },
    ]))])
    .card();
