// Generated from the card store by `just card header`: notes go below the end marker.
//! Splitting Headache {3}{B}
//! Sorcery
//!
//! Choose one —
//! • Target player discards two cards.
//! • Target player reveals their hand. You choose a card from it. That player discards that card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplittingHeadache
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&discard(target_player(), 2), &[TargetSpec::player()]),
        Mode::new(
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
