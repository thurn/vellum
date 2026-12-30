// Generated from the card store by `just card header`: notes go below the end marker.
//! Bulwark {3}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, this enchantment deals X damage to target opponent, where X is
//! the number of cards in your hand minus the number of cards in that player's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bulwark
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Difference(
                    &Amount::Count(&hand_of(&Players::You)),
                    &Amount::Count(&hand_of(&target_player())),
                ),
            }),
    ])
    .card();
