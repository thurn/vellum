// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerebral Confiscation {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent discards two cards.
//! • Target opponent reveals their hand. You choose a nonland card from it. That player discards
//! that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CerebralConfiscation
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card();
