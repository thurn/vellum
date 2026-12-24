// Generated from the card store by `just card header`: notes go below the end marker.
//! Shi'ar Soldier {1}{U}
//! Creature — Shi'ar Soldier, 1/3
//!
//! Flying
//! {U}, {T}: Return another target permanent you control to its owner's hand. Activate only during
//! your turn.
// End of the generated card header.
// Provisional (unread 484574dba5d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiarSoldier
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
            .effect(&return_to_hand(target()))],
    )
    .card();
