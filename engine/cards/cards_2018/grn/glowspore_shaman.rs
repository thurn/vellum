// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowspore Shaman {B}{G}
//! Creature — Elf Shaman, 3/1
//!
//! When this creature enters, mill three cards. You may put a land card from your graveyard on top
//! of your library. (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;
pub static CARD: CardDef = Printed::GlowsporeShaman
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Graveyard, &Players::You, Filter::Types(Types::LAND)),
            count: Amount::Fixed(1),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose),
        },
        put_into_library(those(), LibraryPosition::Top),
    ]))])
    .card();
