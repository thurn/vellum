// Generated from the card store by `just card header`: notes go below the end marker.
//! Commando Raid {2}{R}
//! Instant
//!
//! Until end of turn, target creature you control gains "When this creature deals combat damage to
//! a player, you may have it deal damage equal to its power to target creature that player
//! controls."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandoRaid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::creature().that_player_controls())
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Power(this()),
                },
            )),
    ])
    .card();
