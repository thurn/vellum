// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Mentor {1}{R}
//! Creature — Human Cleric, 2/2
//!
//! Whenever an opponent activates an ability of an artifact, creature, or land on the battlefield,
//! if it isn't a mana ability, this creature deals 2 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarshMentor
    .abilities(&[Ability::triggered(&Trigger::activates_ability_of(
        each_opponent(),
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
    ))
    .effect(&deal_damage_to(that_player(), 2))])
    .card();
