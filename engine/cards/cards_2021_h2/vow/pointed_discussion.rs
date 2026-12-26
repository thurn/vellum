// Generated from the card store by `just card header`: notes go below the end marker.
//! Pointed Discussion {2}{B}
//! Sorcery
//!
//! You draw two cards, lose 2 life, then create a Blood token. (It's an artifact with "{1}, {T},
//! Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::PointedDiscussion
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        lose_life(you(), 2),
        create_tokens(you(), &BLOOD, 1),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0])
        .joined(&[Join::And, Join::Then])])
    .card()
    .creating(&[&BLOOD]);
