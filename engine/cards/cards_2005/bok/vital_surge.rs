// Generated from the card store by `just card header`: notes go below the end marker.
//! Vital Surge {1}{G}
//! Instant — Arcane
//!
//! You gain 3 life.
//! Splice onto Arcane {1}{G} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft 1739d48d894c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::VitalSurge
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 3)),
        Ability::splice_onto(&ARCANE, mana("{1}{G}")),
    ])
    .card();
