// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazandu Stomper {5}{G}
//! Creature — Beast, 6/5
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature enters, return up to two lands you control to their owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::KazanduStomper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Battlefield, &you(), land()),
            count: Amount::Fixed(2),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
        },
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
