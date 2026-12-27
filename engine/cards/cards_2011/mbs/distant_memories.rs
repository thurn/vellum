// Generated from the card store by `just card header`: notes go below the end marker.
//! Distant Memories {2}{U}{U}
//! Sorcery
//!
//! Search your library for a card, exile it, then shuffle. Any opponent may have you put that card
//! into your hand. If no player does, you draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistantMemories
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::Exile),
        Effect::FirstWilling(
            Players::EachOpponent,
            &return_to_hand(those()),
            &draw(you(), 3),
        ),
    ]))])
    .card();
