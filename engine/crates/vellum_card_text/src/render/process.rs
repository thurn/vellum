//! "Repeat the following process for each opponent in turn order. Reveal the top card of your
//! library. That player may pay life equal to that card's mana value. If they do, exile that card.
//! Otherwise, put it into your hand."

use crate::cost::CostPart;
use crate::effect::{Amount, Condition, Effect, Objects, Players};

/// The sentences of that process, where `effect` is what is done for each of `players`.
pub(super) fn reveal_and_offer(players: Players, effect: &Effect) -> Option<Vec<String>> {
    const REVEALED: Objects = Objects::RevealedBy(&Players::You);
    let &Effect::Sequence(
        &[
            Effect::Reveal(Objects::LibraryTop {
                players: &Players::You,
                count: &Amount::Fixed(1),
            }),
            Effect::WithSavedCount(
                &Amount::ManaValue(REVEALED),
                &Effect::Sequence(
                    &[
                        Effect::MayPay {
                            player: Players::ThatPlayer,
                            cost,
                        },
                        Effect::If {
                            condition: Condition::Did,
                            then: &Effect::Exile(REVEALED),
                            otherwise: Some(&Effect::ReturnToHand(REVEALED)),
                        },
                    ],
                ),
            ),
        ],
    ) = effect
    else {
        return None;
    };
    let pays_value = cost.mana == crate::ManaCost::NONE
        && matches!(cost.parts(), [CostPart::LifeFor(Amount::Carried)]);
    (players == Players::EachOpponent && pays_value).then(|| {
        [
            "repeat the following process for each opponent in turn order",
            "reveal the top card of your library",
            "that player may pay life equal to that card's mana value",
            "if they do, exile that card",
            "otherwise, put it into your hand",
        ]
        .map(str::to_owned)
        .to_vec()
    })
}
