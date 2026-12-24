// Generated from the card store by `just card header`: notes go below the end marker.
//! Castigate {W}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it and exile that card.
// End of the generated card header.
// Provisional (unread 30b9f0f2307a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Castigate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
        ]))])
    .card();
