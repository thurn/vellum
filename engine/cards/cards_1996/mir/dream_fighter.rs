// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Fighter {2}{U}
//! Creature — Human Soldier, 1/1
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature and that creature
//! phase out. (While they're phased out, they're treated as though they don't exist. Each one
//! phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::DreamFighter
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_or_becomes_blocked_by(&CREATURE) }).effect(
            &phase_out(Objects::And(&Objects::This, &Objects::TriggeredOn)),
        ),
    ])
    .card();
