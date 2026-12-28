// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizened Mentor {1}{W}
//! Creature — Zombie Cleric, 2/2
//!
//! Whenever an opponent activates an ability of a permanent that isn't a mana ability, you create a
//! 1/1 white Zombie creature token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wizened Mentor
static ZOMBIE: CardDef = Token::ZombieTokenW.card();

pub static CARD: CardDef = Printed::WizenedMentor
    .abilities(&[Ability::triggered(&Trigger::activates_ability_of(
        each_opponent(),
        Filter::Types(Types::PERMANENT),
    ))
    .triggers_once_each_turn()
    .effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
