// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Borders {3}{U}
//! Instant — Arcane
//!
//! Exchange control of two target lands.
//! Splice onto Arcane {3}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// The spells this splices onto.
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::ShiftingBorders
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, land()))
            .effect(&exchange_control(target(), target())),
        Ability::splice_onto(&ARCANE, mana("{3}{U}")),
    ])
    .card();
