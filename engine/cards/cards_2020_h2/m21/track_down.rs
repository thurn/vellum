// Generated from the card store by `just card header`: notes go below the end marker.
//! Track Down {1}{G}
//! Sorcery
//!
//! Scry 3, then reveal the top card of your library. If it's a creature or land card, draw a card.
//! (To scry 3, look at the top three cards of your library, then put any number of them on the
//! bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 2d60535f9d07, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrackDown
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 3),
        reveal(top_of_library(&you(), 1)),
        if_then(
            Condition::Is(
                those(),
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
