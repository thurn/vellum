// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Ritual {1}{R}
//! Instant — Arcane
//!
//! Add {R}{R}{R}.
//! Splice onto Arcane {1}{R} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft 0622e0eeef00: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::DesperateRitual
    .abilities(&[
        Ability::spell().effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3))),
        Ability::splice_onto(&ARCANE, mana("{1}{R}")),
    ])
    .card();
