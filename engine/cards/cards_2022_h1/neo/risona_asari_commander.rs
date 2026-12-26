// Generated from the card store by `just card header`: notes go below the end marker.
//! Risona, Asari Commander {1}{R}{W}
//! Legendary Creature — Human Samurai, 3/3
//!
//! Haste
//! Whenever Risona deals combat damage to a player, if it doesn't have an indestructible counter on
//! it, put an indestructible counter on it.
//! Whenever combat damage is dealt to you, remove an indestructible counter from Risona.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RisonaAsariCommander
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Not(&Condition::Is(
                this(),
                Filter::WithCounter(Some(CounterKind::Indestructible)),
            )))
            .effect(&add_counters(this(), CounterKind::Indestructible, 1)),
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, true))
            .effect(&remove_counters(this(), CounterKind::Indestructible, 1)),
    ])
    .card();
