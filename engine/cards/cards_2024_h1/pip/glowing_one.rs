// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowing One {2}{G}
//! Creature — Zombie Mutant, 2/2
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, they get four rad counters.
//! Whenever a player mills a nonland card, you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GlowingOne
        .keywords(Keywords::DEATHTOUCH)
        .abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&add_player_counters(that_player(), CounterKind::Rad, 4)),
            Ability::triggered(&const { Trigger::mills(Players::EachPlayer, nonland(), false) })
                .effect(&gain_life(you(), 1)),
        ])
        .card();
