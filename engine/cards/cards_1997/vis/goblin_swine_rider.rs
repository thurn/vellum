// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Swine-Rider {R}
//! Creature — Goblin, 1/1
//!
//! Whenever this creature becomes blocked, it deals 2 damage to each attacking creature and each
//! blocking creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IN_COMBAT: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
]);

pub static CARD: CardDef = Printed::GoblinSwineRider
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(IN_COMBAT)),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
