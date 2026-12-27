// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Revelation {X}{3}{B}{B}
//! Sorcery
//!
//! Search your library for up to X cards, put those cards into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread c0673a7fd804, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicRevelation
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Any,
        count: Amount::X,
        found: Found::ToHand,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
