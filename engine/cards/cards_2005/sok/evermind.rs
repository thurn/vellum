// Generated from the card store by `just card header`: notes go below the end marker.
//! Evermind
//! Instant — Arcane
//!
//! (Nonexistent mana costs can't be paid.)
//! Draw a card.
//! Splice onto Arcane {1}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread aff96b741526, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::Evermind
    .abilities(&[
        Ability::spell().effect(&draw(you(), 1)),
        Ability::splice_onto(&ARCANE, mana("{1}{U}")),
    ])
    .card();
