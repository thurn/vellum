// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Maiden {3}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X
//! is the number of cards in their hand minus 4.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronMaiden
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Difference(
                    &Amount::Count(&hand_of(&Players::ThatPlayer)),
                    &Amount::Fixed(4),
                ),
            }),
    ])
    .card();
