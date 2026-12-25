// Generated from the card store by `just card header`: notes go below the end marker.
//! Basim Ibn Ishaq {U}{B}
//! Legendary Creature — Human Assassin, 2/2
//!
//! Whenever you cast a historic spell, draw a card. Basim Ibn Ishaq can't be blocked this turn.
//! This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are historic.)
//! Whenever Basim Ibn Ishaq deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ca2733e727df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasimIbnIshaq
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .triggers_once_each_turn()
            .effect(&sequence(&[
                draw(you(), 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
