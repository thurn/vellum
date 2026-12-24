// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcult Rogue {1}{U/B}{U/B}
//! Creature — Human Rogue, 2/2
//!
//! This creature can't be blocked except by Rogues.
// End of the generated card header.
// Provisional (unread c03d24a72707, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcultRogue
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Rogue)),
    ))])
    .card();
