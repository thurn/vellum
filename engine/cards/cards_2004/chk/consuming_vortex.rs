// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Vortex {1}{U}
//! Instant — Arcane
//!
//! Return target creature to its owner's hand.
//! Splice onto Arcane {3}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft 594598c86bb5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::ConsumingVortex
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
        Ability::splice_onto(&ARCANE, mana("{3}{U}")),
    ])
    .card();
