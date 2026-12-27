// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispering Specter {1}{B}{B}
//! Creature — Phyrexian Specter, 1/1
//!
//! Flying
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that
//! player discards a card for each poison counter they have.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperingSpecter
    .keywords(Keywords::FLYING.union(Keywords::INFECT))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &Effect::Discard {
                    player: that_player(),
                    count: Amount::PlayerCounters(that_player(), CounterKind::Poison),
                },
            ),
        ])),
    ])
    .card();
