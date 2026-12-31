// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust {G}
//! Instant
//!
//! Counter target activated ability from an artifact source. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::ActivatedAbility,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&counter(target()))])
    .card();
