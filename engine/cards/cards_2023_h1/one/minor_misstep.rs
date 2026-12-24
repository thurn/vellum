// Generated from the card store by `just card header`: notes go below the end marker.
//! Minor Misstep {U}
//! Instant
//!
//! Counter target spell with mana value 1 or less.
// End of the generated card header.
// Provisional (unread ff7b1eecf908, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinorMisstep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(1)))
        .effect(&counter(target()))])
    .card();
