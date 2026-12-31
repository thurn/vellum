// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm World {R}
//! World Enchantment
//!
//! At the beginning of each player's upkeep, this enchantment deals X damage to that player, where
//! X is 4 minus the number of cards in their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHORT: Amount = Amount::Difference(
    &Amount::Fixed(4),
    &Amount::Count(&hand_of(&Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::StormWorld
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: SHORT,
            }),
    ])
    .card();
