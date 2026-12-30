// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel of Torture {3}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X
//! is 3 minus the number of cards in their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WheelOfTorture
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Difference(
                    &Amount::Fixed(3),
                    &Amount::Count(&hand_of(&Players::ThatPlayer)),
                ),
            }),
    ])
    .card();
