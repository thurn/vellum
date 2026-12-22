// Generated from the card store by `just card header`: notes go below the end marker.
//! Slith Bloodletter {B}{B}
//! Creature — Slith, 1/1
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 0371a4f266a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlithBloodletter
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
