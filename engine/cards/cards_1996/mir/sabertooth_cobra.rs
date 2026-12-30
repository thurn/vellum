// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabertooth Cobra {2}{G}
//! Creature — Snake, 2/2
//!
//! Whenever this creature deals damage to a player, that player gets a poison counter. The player
//! gets another poison counter at the beginning of their next upkeep unless they pay {2} before
//! that step. (A player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabertoothCobra
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::AddPlayerCounters {
                player: that_player(),
                kind: CounterKind::Poison,
                count: Amount::Fixed(1),
            },
            delay_about(1, Players::ThatPlayer),
        ])),
        Ability::triggered(
            &Trigger::step(TurnStep::Upkeep, Players::ThatPlayer)
                .next()
                .cancelable_by(mana("{2}")),
        )
        .effect(&Effect::AddPlayerCounters {
            player: that_player(),
            kind: CounterKind::Poison,
            count: Amount::Fixed(1),
        }),
    ])
    .card();
