// Generated from the card store by `just card header`: notes go below the end marker.
//! See Beyond {1}{U}
//! Sorcery
//!
//! Draw two cards, then shuffle a card from your hand into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeeBeyond
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        choose(
            you(),
            hand_of(&Players::You),
            Prompt::new(Purpose::Choose).most(1),
        ),
        shuffle_into(you(), those()),
    ]))])
    .card();
