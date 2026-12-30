// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Suspicions {2}{B}{B}
//! Enchantment
//!
//! At the beginning of each opponent's upkeep, that player loses X life, where X is the number of
//! cards in that player's hand minus the number of cards in your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkSuspicions
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .where_x()
            .effect(&Effect::LoseLife {
                player: that_player(),
                amount: Amount::Difference(
                    &Amount::Count(&hand_of(&Players::ThatPlayer)),
                    &Amount::Count(&hand_of(&Players::You)),
                ),
            }),
    ])
    .card();
