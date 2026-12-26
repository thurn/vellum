// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithful Mending {W}{U}
//! Instant
//!
//! You gain 2 life, draw two cards, then discard two cards.
//! Flashback {1}{W}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithfulMending
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 2),
        draw(you(), 2),
        discard(you(), 2),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}{U}"),
        parts: &[],
    }])
    .card();
