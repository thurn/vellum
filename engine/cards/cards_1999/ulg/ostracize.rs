// Generated from the card store by `just card header`: notes go below the end marker.
//! Ostracize {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a creature card from it. That player discards
//! that card.
// End of the generated card header.
// Provisional (unread 3e7f2d857c49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ostracize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
