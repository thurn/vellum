// Generated from the card store by `just card header`: notes go below the end marker.
//! Fires of Undeath {2}{R}
//! Instant
//!
//! Fires of Undeath deals 2 damage to any target.
//! Flashback {5}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread c870e6589af3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiresOfUndeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}"),
        parts: &[],
    }])
    .card();
