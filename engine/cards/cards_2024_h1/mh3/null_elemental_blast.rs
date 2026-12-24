// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Elemental Blast {C}
//! Instant
//!
//! Choose one —
//! • Counter target multicolored spell.
//! • Destroy target multicolored permanent.
// End of the generated card header.
// Phase draft b5e0e760e305: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullElementalBlast
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(TargetKind::Spell, Filter::Multicolored)],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(TargetKind::Permanent, Filter::Multicolored)],
        ),
    ]))])
    .card();
