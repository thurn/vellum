// Generated from the card store by `just card header`: notes go below the end marker.
//! Perish the Thought {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a card from it. That player shuffles that card
//! into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerishTheThought
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            shuffle_into(target_player(), those()),
        ]))])
    .card();
