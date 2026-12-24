// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Vortex {1}{U}
//! Instant — Arcane
//!
//! Return target creature to its owner's hand.
//! Splice onto Arcane {3}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread 594598c86bb5, rulings, ui): `just set debt` says what is left to settle.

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
