// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawtooth Ogre {2}{R}{R}
//! Creature — Ogre, 3/3
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to
//! that creature at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SawtoothOgre
    .abilities(&[
        Ability::triggered(&Trigger::blocks_or_becomes_blocked_by(
            &const { Filter::Types(Types::CREATURE) },
        ))
        .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(Objects::Carried),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
