// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko, Seeking Honor {2}{B/R}
//! Legendary Creature — Human Noble, 2/2
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! Whenever you cast a noncreature spell, Zuko gains first strike until end of turn.
//! Whenever Zuko deals combat damage to a player, put a +1/+1 counter on him.
// End of the generated card header.
// Provisional (unread dc34f49cd2f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZukoSeekingHonor
    .abilities(&[
        firebending(1),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
