// Generated from the card store by `just card header`: notes go below the end marker.
//! Guild Thief {1}{U}
//! Creature — Orc Rogue, 1/1
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! Cunning Action — {3}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 0ffd7e291029, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuildThief
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Cunning Action")])
    .card();
