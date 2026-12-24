// Generated from the card store by `just card header`: notes go below the end marker.
//! Staggershock {2}{R}
//! Instant
//!
//! Staggershock deals 2 damage to any target.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread c754a3af8afc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Staggershock
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::rebound(),
    ])
    .card();
