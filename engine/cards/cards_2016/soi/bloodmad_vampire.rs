// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodmad Vampire {2}{R}
//! Creature — Vampire Berserker, 4/1
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 5ee33c87ce9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodmadVampire
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{R}"))])
    .card();
