// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Blast {1}{R}
//! Sorcery
//!
//! Tome Blast deals 2 damage to any target.
//! Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 9eb0dffad7d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}"),
        parts: &[],
    }])
    .card();
