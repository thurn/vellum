// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispering Snitch {1}{B}
//! Creature — Vampire Rogue, 1/3
//!
//! Whenever you surveil for the first time each turn, this creature deals 1 damage to each opponent
//! and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperingSnitch
    .abilities(&[Ability::triggered(&Trigger::surveils(Players::You))
        .first_time_each_turn()
        .effect(&sequence(&[
            deal_damage_to(each_opponent(), 1),
            gain_life(you(), 1),
        ]))])
    .card();
