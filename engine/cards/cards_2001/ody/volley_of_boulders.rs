// Generated from the card store by `just card header`: notes go below the end marker.
//! Volley of Boulders {8}{R}
//! Sorcery
//!
//! Volley of Boulders deals 6 damage divided as you choose among any number of targets.
//! Flashback {R}{R}{R}{R}{R}{R} (You may cast this card from your graveyard for its flashback cost.
//! Then exile it.)
// End of the generated card header.
// Provisional (unread 1da1d40aea84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolleyOfBoulders
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 6))
        .effect(&deal_divided(6))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{R}{R}{R}{R}{R}{R}"),
        parts: &[],
    }])
    .card();
