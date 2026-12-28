// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of the Dross {1}{B}{B}
//! Sorcery
//!
//! Target player reveals three cards from their hand and you choose one of them. That player
//! discards that card. Then if that player has more cards in hand than you, return Pulse of the
//! Dross to its owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseOfTheDross
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: target_player(),
                among: hand_of(&target_player()),
                count: Amount::Fixed(3),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(those()),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            discard_cards(those()),
            if_then(
                Condition::Compare(
                    Amount::Count(&hand_of(&target_player())),
                    Comparison::MoreThan,
                    Amount::Count(&hand_of(&Players::You)),
                ),
                &return_to_hand(this()),
            ),
        ]))])
    .card();
