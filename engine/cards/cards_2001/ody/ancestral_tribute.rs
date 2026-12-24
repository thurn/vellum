// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Tribute {5}{W}{W}
//! Sorcery
//!
//! You gain 2 life for each card in your graveyard.
//! Flashback {9}{W}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 5a5abd059678, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralTribute
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
        ),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{9}{W}{W}{W}"),
        parts: &[],
    }])
    .card();
