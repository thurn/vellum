// Generated from the card store by `just card header`: notes go below the end marker.
//! Amass the Components {3}{U}
//! Sorcery
//!
//! Draw three cards, then put a card from your hand on the bottom of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::AmassTheComponents
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Hand, &Players::You, Filter::Any),
            count: Amount::Fixed(1),
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::PutOnBottom),
        },
        put_into_library(those(), LibraryPosition::Bottom),
    ]))])
    .card();
