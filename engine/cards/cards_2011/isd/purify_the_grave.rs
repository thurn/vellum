// Generated from the card store by `just card header`: notes go below the end marker.
//! Purify the Grave {W}
//! Instant
//!
//! Exile target card from a graveyard.
//! Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread a69f5ce45c01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurifyTheGrave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{W}"),
        parts: &[],
    }])
    .card();
