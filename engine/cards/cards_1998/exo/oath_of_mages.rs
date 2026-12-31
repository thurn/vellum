// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Mages {1}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses target player who has more life
//! than they do and is their opponent. The first player may have this enchantment deal 1 damage to
//! the second player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A player's life total, read with that player as "you".
const LIFE: Amount = Amount::Life(Players::You);

pub static CARD: CardDef = Printed::OathOfMages
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::opponent_of_carried_with_more(&LIFE))
            .effect(&may(
                Players::ThatPlayer,
                &Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::Fixed(1),
                },
            )),
    ])
    .card();
