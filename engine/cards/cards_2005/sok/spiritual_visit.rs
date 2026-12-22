// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Visit {W}
//! Instant — Arcane
//!
//! Create a 1/1 colorless Spirit creature token.
//! Splice onto Arcane {W} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft 51fe8bf308ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Spiritual Visit
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::SpiritualVisit
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::splice_onto(&ARCANE, mana("{W}")),
    ])
    .card()
    .creating(&[&SPIRIT]);
