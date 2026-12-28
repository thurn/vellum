// Generated from the card store by `just card header`: notes go below the end marker.
//! Embolden {2}{W}
//! Instant
//!
//! Prevent the next 4 damage that would be dealt this turn to any number of targets, divided as you
//! choose.
//! Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::Embolden
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 4))
        .effect(&prevent_next_damage_divided(&Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(4),
        }))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();
