// Generated from the card store by `just card header`: notes go below the end marker.
//! Suppress {2}{B}
//! Sorcery
//!
//! Target player exiles all cards from their hand face down. At the beginning of the end step of
//! that player's next turn, that player returns those cards to their hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Suppress
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::ExileFaceDownLinked(hand_of(
                    &target_player(),
                ))),
                delay_in_their_next_turn(1, target_player()),
            ])),
        Ability::triggered(&Trigger::during_their_next_turn(TurnStep::End))
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
