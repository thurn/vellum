// Generated from the card store by `just card header`: notes go below the end marker.
//! Increasing Ambition {4}{B}
//! Sorcery
//!
//! Search your library for a card and put that card into your hand. If this spell was cast from a
//! graveyard, instead search your library for two cards and put those cards into your hand. Then
//! shuffle.
//! Flashback {7}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncreasingAmbition
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Any,
            count: Amount::Fixed(2),
            found: Found::ToHand,
        },
        &search(you(), Filter::Any, Found::ToHand),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{B}"),
        parts: &[],
    }])
    .card();
