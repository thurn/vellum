// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Dreams {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose an artifact card from it. That player discards
//! that card.
// End of the generated card header.
// Provisional (unread d9670aa6c4c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredDreams
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Types(Types::ARTIFACT)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
