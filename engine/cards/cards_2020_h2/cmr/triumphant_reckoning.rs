// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumphant Reckoning {6}{W}{W}{W}
//! Sorcery
//!
//! Return all artifact, enchantment, and planeswalker cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphantReckoning
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
            Filter::Types(Types::PLANESWALKER),
        ]),
    )))])
    .card();
