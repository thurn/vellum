// Generated from the card store by `just card header`: notes go below the end marker.
//! Disallow {1}{U}{U}
//! Instant
//!
//! Counter target spell, activated ability, or triggered ability. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disallow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability())
        .effect(&counter(target()))])
    .card();
