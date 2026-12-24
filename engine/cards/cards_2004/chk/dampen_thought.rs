// Generated from the card store by `just card header`: notes go below the end marker.
//! Dampen Thought {1}{U}
//! Instant — Arcane
//!
//! Target player mills four cards.
//! Splice onto Arcane {1}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread 35fa331041a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::DampenThought
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4)),
        Ability::splice_onto(&ARCANE, mana("{1}{U}")),
    ])
    .card();
