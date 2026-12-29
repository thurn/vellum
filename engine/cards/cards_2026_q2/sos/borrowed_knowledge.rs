// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowed Knowledge {2}{R}{W}
//! Sorcery
//!
//! Choose one —
//! • Discard your hand, then draw cards equal to the number of cards in target opponent's hand.
//! • Discard your hand, then draw cards equal to the number of cards discarded this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Discard your hand."
const DISCARD_HAND: Effect = Effect::Discard {
    player: you(),
    count: Amount::Count(&hand_of(&Players::You)),
};

pub static CARD: CardDef = Printed::BorrowedKnowledge
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                DISCARD_HAND,
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&cards_in(Zone::Hand, &target_player(), Filter::Any)),
                },
            ]),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &sequence(&[
                DISCARD_HAND,
                Effect::Draw {
                    player: you(),
                    count: Amount::DiscardedThisWayBy(Players::You),
                },
            ]),
            &[],
        ),
    ]))])
    .card();
