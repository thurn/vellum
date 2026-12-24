// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemaw Kavu {5}{R}
//! Creature — Kavu, 4/2
//!
//! Echo {5}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, it deals 2 damage to target creature.
//! When this creature leaves the battlefield, it deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 42d135fb11a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremawKavu
    .abilities(&[
        Ability::echo(mana("{5}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
