// Generated from the card store by `just card header`: notes go below the end marker.
//! Appetite for Brains {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a card from it with mana value 4 or greater and
//! exile that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppetiteForBrains
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), mana_value_at_least(4)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
        ]))])
    .card();
