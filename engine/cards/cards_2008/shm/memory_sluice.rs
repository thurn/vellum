// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Sluice {U/B}
//! Sorcery
//!
//! Target player mills four cards.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Provisional (unread 8ca17b2ac3f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorySluice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4))])
    .casting(&[CastingOption::Conspire])
    .card();
